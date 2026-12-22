use std::net::{Ipv4Addr, TcpListener as StdTcpListener};

use rmcp::ServerHandler;
use serde_json::json;

use crate::{
    dao::{
        activity_data::{ActivityData, HrZones},
        equipment::EquipmentKind,
        workout_step::StepType,
    },
    dto::{
        activities::ActivityDetails,
        app::Settings,
        equipment::{
            EquipmentItem, ExerciseLoading, LoadedExercise, LoadingIssue, LoadingIssueKind,
        },
    },
    mcp::{
        confirm::{Change, detail, escape, workout_sets},
        output::{LoadingIssueOut, Units, heart_rate, sets_heart_rate_of},
        serve,
        server::CoachServer,
        status::{STATUS_ARG, status},
        tools::{
            equipment::{equipment_label, loading_text, parse_equipment_kind},
            exercises::parse_reps_range,
            workouts::{StepParams, build_steps},
        },
    },
    tests::common::{self, test_db},
};

/// The tools that change something, the memories of the assistant included.
const WRITE_TOOLS: [&str; 17] = [
    "add_body_metric",
    "apply_progression_suggestion",
    "delete_equipment",
    "forget",
    "remember",
    "save_equipment",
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
