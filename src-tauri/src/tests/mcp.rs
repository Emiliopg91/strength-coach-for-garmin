use std::{
    net::{Ipv4Addr, TcpListener as StdTcpListener},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
};

use hyper::http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    model::{CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock},
    service::RequestContext,
};
use serde_json::json;

use crate::{
    dao::{
        activities::data::{ActivityData, HrZones},
        equipment::EquipmentKind,
        workouts::step::StepType,
    },
    dto::{
        activities::{ActivityDetails, ActivityStepDto, NewActivitySet},
        app::Settings,
        equipment::{
            EquipmentItem, ExerciseLoading, LoadedExercise, LoadingIssue, LoadingIssueKind,
        },
        foods::{Food, FoodDay, FoodMeal, FoodNutrients, FoodServing, LoggedFood},
    },
    logic::assistant::helpers::state::WebAccess,
    mcp::{
        CONVERSATION_HEADER,
        confirm::{Change, detail, escape, new_activity_sets, workout_sets},
        more_changes::{MORE_CHANGES_ARG, more_changes, with_more_changes},
        output::{
            BodyBatteryOut, LoadingIssueOut, Units, average_percentages, date_time, heart_rate,
            parse_date_time, sets_heart_rate_of,
        },
        serve,
        server::{CoachServer, conversation_id, unasked_answer},
        status::{STATUS_ARG, status},
        tools::{
            activities::{NewSetParams, build_new_sets},
            equipment::{equipment_label, loading_text, parse_equipment_kind},
            exercises::parse_reps_range,
            foods::{FoodDayOut, FoodOut, amount_text, servings_of},
            web::{APPROVE_TOOL, SEARCH_TOOL, searching},
            workouts::{StepParams, build_steps},
        },
    },
    tests::common::{self, test_db},
};

/// The tools that change something, the memories of the assistant included.
const WRITE_TOOLS: [&str; 33] = [
    "add_body_composition",
    "apply_progression_suggestion",
    "copy_meal",
    "create_activity",
    "create_custom_food",
    "create_custom_meal",
    "delete_activity",
    "delete_body_composition",
    "delete_body_measurements",
    "delete_equipment",
    "delete_equipment_zone",
    "delete_logged_food",
    "forget",
    "log_custom_meal",
    "log_food",
    "remember",
    "reschedule_workout",
    "save_body_measurements",
    "save_equipment",
    "save_equipment_zone",
    "save_macros",
    "save_workout",
    "schedule_workout",
    "set_exercise_loading",
    "set_exercise_progression",
    "set_progression_status",
    "set_workout_status",
    "sync_from_connect",
    "unschedule_workout",
    "update_activity",
    "update_activity_sets",
    "update_logged_food",
    "update_user",
];

fn steps(value: serde_json::Value) -> Vec<StepParams> {
    serde_json::from_value(value).unwrap()
}

async fn units() -> Units {
    Units::new(&Settings::load(&test_db().await).await)
}

/// A server with no tools, to test the transport.
struct EmptyServer;
impl ServerHandler for EmptyServer {}

const INITIALIZE: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#;

#[tokio::test]
async fn http_server_requires_the_token() {
    let listener = StdTcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!(
        "http://127.0.0.1:{}/mcp",
        listener.local_addr().unwrap().port()
    );
    tokio::spawn(serve(listener, "secret".into(), || EmptyServer));

    let client = reqwest::Client::new();
    let post = |authorization: Option<&str>| {
        let mut request = client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream")
            .body(INITIALIZE);
        if let Some(value) = authorization {
            request = request.header("Authorization", value);
        }
        request.send()
    };

    assert_eq!(post(None).await.unwrap().status(), 401);
    assert_eq!(post(Some("Bearer wrong")).await.unwrap().status(), 401);
    let response = post(Some("Bearer secret")).await.unwrap();
    assert_eq!(response.status(), 200);
    assert!(response.text().await.unwrap().contains("protocolVersion"));
}

/// A server that answers each call with the conversation it comes from.
struct ConversationServer;
impl ServerHandler for ConversationServer {
    async fn call_tool(
        &self,
        _: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let id = conversation_id(context.extensions.get::<Parts>());
        Ok(CallToolResult::success(vec![ContentBlock::text(format!("from {id:?}"))]).into())
    }
}

#[tokio::test]
async fn calls_without_session_tell_their_conversation() {
    let listener = StdTcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!(
        "http://127.0.0.1:{}/mcp",
        listener.local_addr().unwrap().port()
    );
    let servers = Arc::new(AtomicU32::new(0));
    let made = servers.clone();
    tokio::spawn(serve(listener, "secret".into(), move || {
        made.fetch_add(1, Ordering::Relaxed);
        ConversationServer
    }));

    let call = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {
            "name": "log_food",
            "arguments": {},
            "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
                "io.modelcontextprotocol/clientCapabilities": {},
            },
        },
    });
    for _ in 0..2 {
        let response = reqwest::Client::new()
            .post(&url)
            .header("Authorization", "Bearer secret")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream")
            .header("MCP-Protocol-Version", "2026-07-28")
            .header("Mcp-Method", "tools/call")
            .header("Mcp-Name", "log_food")
            .header(CONVERSATION_HEADER, "42")
            .body(call.to_string())
            .send()
            .await
            .unwrap();
        let body = response.text().await.unwrap();
        assert!(body.contains("from Some(42)"), "{body}");
    }
    // Nothing kept in the server reaches the next call
    assert_eq!(servers.load(Ordering::Relaxed), 2);
}

#[test]
fn deletions_and_web_are_asked_even_after_accepting_all() {
    assert_eq!(unasked_answer(Some(true), false), Some(true));
    assert_eq!(unasked_answer(Some(true), true), None);
    for deletion in [false, true] {
        assert_eq!(unasked_answer(Some(false), deletion), Some(false));
        assert_eq!(unasked_answer(None, deletion), None);
    }
}

#[tokio::test]
async fn the_web_is_asked_once_per_question() {
    for approved in [true, false] {
        let access = WebAccess::default();
        let asked = AtomicU32::new(0);
        let ask = || async {
            asked.fetch_add(1, Ordering::Relaxed);
            // Lets the other access ask meanwhile
            tokio::task::yield_now().await;
            approved
        };
        let answers = tokio::join!(access.get_or_ask(ask()), access.get_or_ask(ask()));
        assert_eq!(answers, (approved, approved));
        assert_eq!(access.get_or_ask(ask()).await, approved);
        assert_eq!(asked.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn tells_what_is_searched_on_the_web() {
    let told = |input: serde_json::Value| {
        searching(
            input.as_object().unwrap(),
            crate::utils::translations::Languages::Spanish,
        )
    };
    assert_eq!(
        told(json!({ "query": " creatina y fuerza " })),
        "Buscando en internet \"creatina y fuerza\""
    );
    let long = told(json!({ "query": "a".repeat(200) }));
    assert!(long.ends_with("a…\""), "{long}");
    // Opening a page
    assert_eq!(
        told(json!({ "url": "https://example.com" })),
        "Buscando en internet"
    );
}

#[test]
fn has_the_tools_for_the_web() {
    // The names each provider is told, or not offered
    assert!(CoachServer::tools().get(APPROVE_TOOL).is_some());
    assert!(CoachServer::tools().get(SEARCH_TOOL).is_some());
}

#[tokio::test]
async fn the_changes_tell_if_more_follow() {
    for tool in CoachServer::tools().list_all() {
        let required = tool.input_schema["required"].as_array().unwrap();
        assert_eq!(
            required.contains(&json!(MORE_CHANGES_ARG)),
            WRITE_TOOLS.contains(&tool.name.as_ref()),
            "{}",
            tool.name
        );
    }
    for (arguments, more) in [
        (json!({ "moreChanges": true }), true),
        (json!({ "moreChanges": false }), false),
        (json!({}), false),
    ] {
        let told = with_more_changes(arguments.as_object(), async { more_changes() }).await;
        assert_eq!(told, more, "{arguments}");
    }
}

#[test]
fn only_the_read_tools_are_read_only() {
    let mut changing: Vec<String> = CoachServer::tools()
        .list_all()
        .into_iter()
        .filter(|t| {
            !t.annotations
                .as_ref()
                .and_then(|a| a.read_only_hint)
                .unwrap_or(false)
        })
        .map(|t| t.name.to_string())
        .collect();
    changing.sort();
    assert_eq!(changing, WRITE_TOOLS);
}

#[tokio::test]
async fn builds_a_block_of_sets() {
    let built = build_steps(
        &units().await,
        &steps(json!([
            { "kind": "warmup", "exerciseId": "28:61", "reps": 15 },
            { "kind": "exercise", "exerciseId": "28:6", "reps": 8, "weight": 90 },
            { "kind": "rest", "seconds": 120 },
            { "kind": "repeat", "repeatFrom": 1, "reps": 3 },
            { "kind": "exercise", "exerciseId": "4:21", "reps": 5, "oneRmPct": 80 },
            { "kind": "rest" },
        ])),
    )
    .unwrap();

    assert_eq!(built.len(), 6);
    assert_eq!(
        built.iter().map(|s| s.idx).collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5]
    );
    assert_eq!((built[1].ex_cat, built[1].ex_id), (Some(28), Some(6)));
    assert_eq!(built[1].weight, Some(900));
    assert_eq!(built[1].reps, Some(Some(8)));
    assert_eq!(built[2].time, Some(Some(120)));
    assert_eq!(built[3].kind, StepType::Repeat);
    assert_eq!(
        (built[3].begin_idx, built[3].reps),
        (Some(1), Some(Some(3)))
    );
    // The app resolves the load of a percentage itself
    assert_eq!((built[4].one_rm_pct, built[4].weight), (Some(80), None));
    // Until the lap button
    assert_eq!(built[5].time, None);
}

#[tokio::test]
async fn rejects_invalid_steps() {
    let units = units().await;
    for (case, value) in [
        ("no steps", json!([])),
        ("unknown kind", json!([{ "kind": "jump" }])),
        (
            "exercise without id",
            json!([{ "kind": "exercise", "reps": 8 }]),
        ),
        (
            "bad exercise id",
            json!([{ "kind": "exercise", "exerciseId": "bench" }]),
        ),
        (
            "zero reps",
            json!([{ "kind": "exercise", "exerciseId": "4:21", "reps": 0 }]),
        ),
        (
            "negative weight",
            json!([{ "kind": "exercise", "exerciseId": "4:21", "weight": -5 }]),
        ),
        (
            "percentage over 100",
            json!([{ "kind": "exercise", "exerciseId": "4:21", "oneRmPct": 120 }]),
        ),
        ("zero seconds", json!([{ "kind": "rest", "seconds": 0 }])),
        (
            "repeat first",
            json!([{ "kind": "repeat", "repeatFrom": 0, "reps": 3 }]),
        ),
        (
            "repeat without times",
            json!([
                { "kind": "exercise", "exerciseId": "4:21" },
                { "kind": "repeat", "repeatFrom": 0 },
            ]),
        ),
        (
            "repeat of a repeat",
            json!([
                { "kind": "exercise", "exerciseId": "4:21" },
                { "kind": "repeat", "repeatFrom": 0, "reps": 2 },
                { "kind": "repeat", "repeatFrom": 1, "reps": 2 },
            ]),
        ),
    ] {
        assert!(
            build_steps(&units, &steps(value)).is_err(),
            "{case} accepted"
        );
    }
}

#[test]
fn reads_a_reps_range() {
    assert_eq!(parse_reps_range("8-10-12").as_deref(), Some("8-10-12"));
    assert_eq!(parse_reps_range(" 6 - 8 ").as_deref(), Some("6-8"));
    for range in ["8", "12-10", "8-8", "0-5", "8-x", "", "8--10"] {
        assert_eq!(parse_reps_range(range), None, "{range} accepted");
    }
}

#[test]
fn escapes_what_markdown_would_format() {
    assert_eq!(escape("Día *A* | B_2"), "Día \\*A\\* \\| B\\_2");
    assert_eq!(escape("one\n two "), "one / two");
}

#[tokio::test]
async fn details_a_change_as_a_table() {
    let units = units().await;
    let table = detail(
        &units,
        "Change:".into(),
        &[Change::new("RPE", "7", "8"), Change::added("Notes", "a|b")],
    );
    let lines: Vec<&str> = table.lines().collect();
    assert_eq!(lines[0], "Change:");
    assert_eq!(lines[1], "");
    assert_eq!(lines[3], "|---|---|---|");
    assert_eq!(lines[4], "| RPE | 7 | **8** |");
    assert_eq!(lines[5], "| Notes | - | **a\\|b** |");

    let added = detail(&units, "New:".into(), &[Change::added("Weight", "80 kg")]);
    assert!(added.contains("|---|---|\n| Weight | **80 kg** |"));
    assert_eq!(detail(&units, "Only this.".into(), &[]), "Only this.");
}

#[tokio::test]
async fn sums_up_the_sets_of_a_workout() {
    let units = units().await;
    let built = build_steps(
        &units,
        &steps(json!([
            { "kind": "warmup", "exerciseId": "28:6", "reps": 15 },
            { "kind": "exercise", "exerciseId": "28:6", "reps": 8, "weight": 90 },
            { "kind": "rest", "seconds": 120 },
            { "kind": "repeat", "repeatFrom": 1, "reps": 3 },
            { "kind": "exercise", "exerciseId": "28:6", "reps": 6, "weight": 95 },
            { "kind": "exercise", "exerciseId": "4:21", "reps": 5, "oneRmPct": 80 },
        ])),
    )
    .unwrap();
    let unit = units.weight_unit();
    assert_eq!(
        workout_sets(&units, &built),
        vec![
            ((28, 6), format!("3 x 8 · 90 {unit}, 1 x 6 · 95 {unit}")),
            ((4, 21), "1 x 5 · 80% 1RM".to_string()),
        ]
    );
}

#[tokio::test]
async fn tells_what_cant_be_loaded() {
    let units = units().await;
    let issue = LoadingIssue {
        kind: LoadingIssueKind::Weight,
        exercises: vec![LoadedExercise {
            ex_cat: 4,
            ex_id: 21,
        }],
        weight: Some(61.0),
        dumbbells: None,
        nearest: vec![60.0, 62.5],
        steps: vec![1, 4],
    };
    assert_eq!(
        units.loading_issue(&issue),
        LoadingIssueOut {
            kind: "weight",
            exercise_ids: vec!["4:21".to_string()],
            weight: Some(units.weight(61.0)),
            dumbbells: None,
            nearest: vec![units.weight(60.0), units.weight(62.5)],
            steps: vec![1, 4],
        }
    );
}

#[tokio::test]
async fn names_the_equipment() {
    let units = units().await;
    assert_eq!(
        parse_equipment_kind(" adjustabledumbbell ").unwrap(),
        EquipmentKind::AdjustableDumbbell
    );
    assert!(parse_equipment_kind("kettlebell").is_err());
    let unit = units.weight_unit();
    let plate = units.weight(20.0);
    assert!(
        equipment_label(&units, EquipmentKind::Plate, "", 2000)
            .ends_with(&format!(" {plate} {unit}"))
    );
    assert!(
        equipment_label(&units, EquipmentKind::Barbell, " Olympic ", 2000).ends_with(" Olympic")
    );
}

#[tokio::test]
async fn describes_how_an_exercise_is_loaded() {
    let units = units().await;
    let item = |id, kind, name: &str| EquipmentItem {
        id,
        zone: 1,
        kind,
        name: name.to_string(),
        weight: 2000,
        weights: Vec::new(),
        count: 1,
        exercises: 0,
    };
    let items = [
        item(1, EquipmentKind::Dumbbell, "Short"),
        item(2, EquipmentKind::Ballast, "Vest"),
    ];
    let loading = ExerciseLoading {
        bar: Some(1),
        ballast: Some(2),
        dumbbells: Some(1),
        bands: false,
        plates: false,
    };
    let text = loading_text(&units, Some(&loading), &items);
    assert!(text.contains("Short x1 + "), "{text}");
    assert!(text.ends_with(" Vest"), "{text}");
    assert_eq!(loading_text(&units, None, &items), "-");
}

#[test]
fn sums_up_the_heart_rate() {
    let mut activity = common::activity(1);
    let mut data = common::additional_data(1);
    data.heart_rates = Some(vec![
        100,
        110,
        120,
        ActivityData::INVALID_HEAR_RATE,
        130,
        115,
    ]);
    data.hr_zones = Some(ActivityData::build_hr_zones_blob(&HrZones {
        boundaries: vec![90, 108, 126, 144, 162, 180],
        times: vec![120, 60, 0, 0, 0],
    }));
    activity.data = Some(data);
    let details = ActivityDetails::from((&activity, &[][..], &[][..], &[][..]));

    let hr = heart_rate(&details).unwrap();

    assert_eq!((hr.avg, hr.max, hr.min), (115, 130, 100));
    assert_eq!(hr.zones.len(), 5);
    assert_eq!(hr.zones[0].minutes, 2.0);
    assert_eq!((hr.zones[1].from_bpm, hr.zones[1].to_bpm), (108, 126));
}

#[tokio::test]
async fn gives_the_heart_rate_of_each_set() {
    let mut activity = common::activity(1);
    let mut data = common::additional_data(1);
    data.heart_rates = Some(vec![100, 120, 140, 110, 90]);
    data.record_times = Some(ActivityData::build_record_times_blob(&[0, 10, 20, 30, 40]));
    activity.data = Some(data);
    let mut first = common::set(1, 0, (0, 0), 10, 50.0);
    (first.start_offset, first.duration) = (Some(0), Some(25));
    let mut rest = common::set(1, 1, (0, 0), 10, 50.0);
    (rest.start_offset, rest.duration) = (Some(30), Some(20));
    let unknown = common::set(1, 2, (0, 0), 10, 50.0);
    let details = ActivityDetails::from((&activity, &[][..], &[first, rest, unknown][..], &[][..]));

    let sets = units()
        .await
        .sets(&details.steps, &sets_heart_rate_of(&details));

    let json = serde_json::to_value(&sets).unwrap();
    assert_eq!(
        json[0]["heartRate"],
        json!({"avg": 120, "max": 140, "min": 100, "start": 100, "end": 140})
    );
    assert_eq!(
        json[1]["heartRate"],
        json!({"avg": 100, "max": 110, "min": 90, "start": 110, "end": 90})
    );
    assert!(json[2].get("heartRate").is_none());
}

#[test]
fn averages_the_best_performance_of_each_exercise() {
    let set = |idx, exercise, intensity, performance| {
        let mut set = common::set(1, idx, exercise, 8, 50.0);
        set.intensity = Some(intensity);
        set.performance = performance;
        ActivityStepDto::from(&set)
    };
    let steps = [
        set(0, (0, 1), 70, Some(98)),
        // Tired, it doesn't lower the best one
        set(1, (0, 1), 70, Some(90)),
        set(2, (0, 2), 81, Some(101)),
        set(3, (0, 3), 81, None),
    ];

    // Both rounded, not truncated
    assert_eq!(average_percentages(&steps), (Some(76), Some(100)));
    assert_eq!(average_percentages(&[]), (None, None));
}

#[test]
fn tells_what_an_activity_took_of_the_body_battery() {
    assert_eq!(
        serde_json::to_value(BodyBatteryOut::from((69, 55))).unwrap(),
        json!({ "start": 69, "end": 55, "change": -14 })
    );
}

#[test]
fn no_heart_rate_without_samples() {
    let activity = common::activity(1);
    let details = ActivityDetails::from((&activity, &[][..], &[][..], &[][..]));

    assert_eq!(heart_rate(&details), None);
}

#[test]
fn every_tool_takes_a_status() {
    for tool in CoachServer::tools().list_all() {
        let schema = &tool.input_schema;
        assert!(
            schema["properties"].get(STATUS_ARG).is_some(),
            "{} has no status",
            tool.name
        );
        assert!(
            schema["required"]
                .as_array()
                .is_some_and(|r| r.contains(&STATUS_ARG.into())),
            "{} doesn't require the status",
            tool.name
        );
    }
}

#[test]
fn reads_the_status_of_a_call() {
    let args = |value: serde_json::Value| value.as_object().cloned();
    assert_eq!(
        status(args(json!({ "status": " Leyendo tu historial " })).as_ref()),
        Some("Leyendo tu historial".to_string())
    );
    assert_eq!(status(args(json!({ "status": "  " })).as_ref()), None);
    assert_eq!(status(args(json!({ "id": 1 })).as_ref()), None);
    assert_eq!(status(None), None);
    let long = status(args(json!({ "status": "a".repeat(100) })).as_ref()).unwrap();
    assert_eq!(long.chars().count(), 81);
}

fn new_sets(value: serde_json::Value) -> Vec<NewSetParams> {
    serde_json::from_value(value).unwrap()
}

/// Two sets planned as 8 x 80 kg with a rest between them.
fn draft_sets() -> Vec<NewActivitySet> {
    let set = NewActivitySet {
        ex_cat: Some(28),
        ex_id: Some(6),
        kind: StepType::Exercise,
        reps: 8,
        reps_ref: Some(8),
        weight: 80.0,
        weight_ref: Some(80.0),
        duration: None,
        duration_ref: None,
    };
    let rest = NewActivitySet {
        ex_cat: None,
        ex_id: None,
        kind: StepType::Rest,
        reps: 0,
        reps_ref: None,
        weight: 0.0,
        weight_ref: None,
        duration: Some(120),
        duration_ref: Some(120),
    };
    vec![set.clone(), rest, set]
}

#[tokio::test]
async fn creates_an_activity_from_a_draft() {
    let units = units().await;
    let draft = draft_sets();

    assert_eq!(
        build_new_sets(&units, draft.clone(), None).unwrap(),
        draft,
        "without sets, the draft as it is"
    );

    let sets = build_new_sets(
        &units,
        draft.clone(),
        Some(&new_sets(json!([
            { "draftIndex": 0 },
            { "draftIndex": 1, "seconds": 90 },
            { "draftIndex": 2, "reps": 6 },
            { "draftIndex": 2, "exerciseId": "4:21" },
            { "draftIndex": 2, "seconds": 30 },
        ]))),
    )
    .unwrap();

    assert_eq!(sets[0], draft[0]);
    assert_eq!(
        (sets[1].duration, sets[1].duration_ref),
        (Some(90), Some(120))
    );
    // What was planned stays, to compare
    assert_eq!((sets[2].reps, sets[2].reps_ref), (6, Some(8)));
    assert_eq!(sets[2].weight, 80.0);
    // But not for another exercise
    assert_eq!((sets[3].ex_cat, sets[3].ex_id), (Some(4), Some(21)));
    assert_eq!((sets[3].reps_ref, sets[3].weight_ref), (None, None));
    // By time instead of by reps
    assert_eq!(
        (sets[4].reps, sets[4].reps_ref, sets[4].duration),
        (0, None, Some(30))
    );
}

#[tokio::test]
async fn creates_an_activity_from_scratch() {
    let units = units().await;
    let sets = build_new_sets(
        &units,
        Vec::new(),
        Some(&new_sets(json!([
            { "kind": "warmup", "seconds": 300 },
            { "kind": "warmup", "exerciseId": "28:6", "reps": 15 },
            { "exerciseId": "28:6", "reps": 8, "weight": 90 },
            { "kind": "rest" },
            { "exerciseId": "28:6", "reps": 8, "weight": 90 },
            { "exerciseId": "28:6", "seconds": 40 },
        ]))),
    )
    .unwrap();

    assert_eq!(sets.len(), 6);
    assert_eq!(sets[2].weight, units.kg(90.0));
    let (unit, exercise) = (units.weight_unit(), units.exercise(28, 6));
    let warmup = units.text("step_type_warmup");
    assert_eq!(
        new_activity_sets(&units, &sets),
        vec![
            (warmup.clone(), "1 x 300 s".to_string()),
            (format!("{exercise} ({warmup})"), "1 x 15".to_string()),
            (exercise, format!("2 x 8 · 90 {unit}, 1 x 40 s")),
        ]
    );
}

#[tokio::test]
async fn rejects_invalid_new_sets() {
    let units = units().await;
    for (case, value) in [
        ("not in the draft", json!([{ "draftIndex": 3 }])),
        ("unknown kind", json!([{ "kind": "repeat", "reps": 3 }])),
        ("no exercise", json!([{ "reps": 8 }])),
        ("nothing done", json!([{ "exerciseId": "28:6" }])),
        ("zero reps", json!([{ "draftIndex": 0, "reps": 0 }])),
        (
            "reps and time",
            json!([{ "exerciseId": "28:6", "reps": 8, "seconds": 30 }]),
        ),
        (
            "negative weight",
            json!([{ "draftIndex": 0, "weight": -5 }]),
        ),
        ("rest with reps", json!([{ "draftIndex": 1, "reps": 5 }])),
        (
            "rest with exercise",
            json!([{ "draftIndex": 1, "exerciseId": "28:6" }]),
        ),
    ] {
        assert!(
            build_new_sets(&units, draft_sets(), Some(&new_sets(value))).is_err(),
            "{case} accepted"
        );
    }
}

#[test]
fn reads_a_local_date_and_time() {
    let start = parse_date_time(" 2026-01-15 18:05 ").unwrap();
    assert_eq!(date_time(start), "2026-01-15 18:05");
    assert_eq!(parse_date_time("2026-01-15T18:05"), Ok(start));
    for text in ["2026-01-15", "18:05", "2026-13-01 10:00", ""] {
        assert!(parse_date_time(text).is_err(), "{text} accepted");
    }
}

fn serving(unit: &str, units: f64) -> FoodServing {
    FoodServing {
        id: "64".into(),
        unit: unit.into(),
        units,
        nutrients: FoodNutrients {
            calories: Some(111.0),
            protein: Some(22.39),
            ..Default::default()
        },
    }
}

#[test]
fn the_amounts_of_food_are_in_the_unit_of_the_serving() {
    let (grams, hundreds) = (serving("g", 100.0), serving("100g", 1.0));
    assert_eq!(servings_of(&grams, 60.0), Ok(0.6));
    assert_eq!(servings_of(&hundreds, 2.0), Ok(2.0));
    for amount in [0.0, -1.0, 10_001.0, f64::NAN] {
        assert!(servings_of(&grams, amount).is_err(), "{amount}");
    }
    assert_eq!(amount_text(&grams, 60.0), "60 g");
    assert_eq!(amount_text(&hundreds, 1.333), "1.33 × 100g");
}

#[test]
fn tells_the_food_of_a_day() {
    let day = FoodDay {
        goals: FoodNutrients {
            calories: Some(2851.0),
            ..Default::default()
        },
        meals: vec![FoodMeal {
            id: 1,
            name: "LUNCH".into(),
            nutrients: FoodNutrients::default(),
            goals: FoodNutrients::default(),
            foods: vec![LoggedFood {
                log_id: "a".into(),
                name: "Pechuga".into(),
                brand: None,
                quantity: 0.6,
                serving: Some(serving("g", 100.0)),
                food: None,
                nutrients: FoodNutrients {
                    calories: Some(66.6),
                    ..Default::default()
                },
            }],
        }],
    };
    let date = parse_date_time("2026-12-28 00:00").unwrap();
    assert_eq!(
        serde_json::to_value(FoodDayOut::new(date, &day, false)).unwrap(),
        json!({
            "date": "2026-12-28", "goals": { "caloriesKcal": 2851.0 }, "macrosEntered": false,
            "meals": [{
                "mealId": 1, "name": "LUNCH", "eaten": {}, "goals": {},
                "foods": [{ "logId": "a", "name": "Pechuga", "amount": 60.0, "unit": "g", "caloriesKcal": 66.6 }],
            }],
        })
    );

    let food = Food {
        id: "66".into(),
        name: "Pechuga".into(),
        brand: None,
        source: "FATSECRET".into(),
        region: None,
        language: None,
        servings: vec![serving("g", 100.0)],
        last: None,
    };
    assert_eq!(
        serde_json::to_value(FoodOut::from(&food)).unwrap(),
        json!({
            "foodId": "66", "name": "Pechuga",
            "servings": [{ "servingId": "64", "unit": "g", "units": 100.0, "caloriesKcal": 111.0, "proteinG": 22.4 }],
        })
    );
}
