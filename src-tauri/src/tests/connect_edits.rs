use std::collections::HashMap;

use rusqlite_orm::dao::Repository;
use serde_json::json;

use crate::{
    dao::{
        activity::ActivityRepository,
        activity_step::ActivityStepRepository,
        exercise::{Exercise, GENERIC_EXERCISE_ID},
        workout_step::StepType,
    },
    dto::activities::ActivityStepDto,
    garmin::connect::{
        ConnectActivityEdits,
        activities::{ConnectSetEdit, activity_edits},
        client::{ActivityDetails, ExerciseCandidate, ExerciseSetType, ExerciseSets},
    },
    logic::{
        activities::helpers::{
            connect_edits::apply_connect_edits,
            import::{ParsedFiles, import_file_list},
        },
        garmin::helpers::connect::activities::build_exercise_sets,
    },
    tests::common,
};

const BENCH: (u16, u16) = (0, 1);
const EZ_CURL: (u16, u16) = (7, 38);
const HYPEREXTENSION: u16 = 13;

fn details(summary: serde_json::Value, description: Option<&str>) -> ActivityDetails {
    serde_json::from_value(json!({
        "activityId": 1,
        "description": description,
        "summaryDTO": summary,
    }))
    .unwrap()
}

fn sets(sets: serde_json::Value) -> ExerciseSets {
    serde_json::from_value(json!({ "activityId": 1, "exerciseSets": sets })).unwrap()
}

fn set_edit(
    idx: u16,
    category: &str,
    name: Option<&str>,
    reps: u16,
    weight: Option<u16>,
) -> ConnectSetEdit {
    ConnectSetEdit {
        idx,
        category: category.to_string(),
        name: name.map(str::to_string),
        reps: Some(reps),
        weight,
    }
}

#[test]
fn edits_take_the_likeliest_exercise_of_each_active_set() {
    let sets = sets(json!([
        {
            "setType": "ACTIVE",
            "messageIndex": 2,
            "repetitionCount": 8,
            "weight": 68000.0,
            "exercises": [
                { "category": "BENCH_PRESS", "name": "BARBELL_BENCH_PRESS", "probability": 30.0 },
                { "category": "CURL", "name": "STANDING_EZ_BAR_BICEPS_CURL", "probability": 70.0 },
            ],
        },
        // Generic exercises come without name
        {
            "setType": "ACTIVE",
            "messageIndex": 4,
            "repetitionCount": 15,
            "weight": null,
            "exercises": [{ "category": "HYPEREXTENSION", "name": "", "probability": 100.0 }],
        },
        { "setType": "REST", "messageIndex": 3, "exercises": [] },
        // Not tied to a set of the file
        {
            "setType": "ACTIVE",
            "repetitionCount": 5,
            "exercises": [{ "category": "CURL", "name": "HAMMER_CURL", "probability": 100.0 }],
        },
    ]));

    let edits = activity_edits(None, Some(&sets));

    assert_eq!(
        edits.sets,
        [
            set_edit(2, "CURL", Some("STANDING_EZ_BAR_BICEPS_CURL"), 8, Some(680)),
            ConnectSetEdit {
                weight: None,
                ..set_edit(4, "HYPEREXTENSION", None, 15, None)
            },
        ]
    );
    assert_eq!((edits.notes, edits.rpe, edits.feeling), (None, None, None));
}

#[test]
fn edits_bring_notes_and_effort_in_the_app_scale() {
    let details = details(
        json!({ "directWorkoutRpe": 80, "directWorkoutFeel": 75.0 }),
        Some("Heavy day"),
    );

    let edits = activity_edits(Some(&details), None);

    assert_eq!(
        edits,
        ConnectActivityEdits {
            notes: Some("Heavy day".to_string()),
            location: None,
            rpe: Some(8),
            feeling: Some(3),
            sets: Vec::new(),
        }
    );

    let blank = details_without_effort();
    assert_eq!(
        activity_edits(Some(&blank), None),
        ConnectActivityEdits::default()
    );
}

fn details_without_effort() -> ActivityDetails {
    details(json!({ "duration": 3600.0 }), Some("  "))
}

#[tokio::test]
async fn keys_are_found_by_category_and_exercise_names() {
    let db = common::test_db().await;
    let pairs = [
        ("BENCH_PRESS".to_string(), "BARBELL_BENCH_PRESS".to_string()),
        ("HYPEREXTENSION".to_string(), String::new()),
        // Exercise of another category
        ("CURL".to_string(), "BARBELL_BENCH_PRESS".to_string()),
        (
            "NOT_A_CATEGORY".to_string(),
            "BARBELL_BENCH_PRESS".to_string(),
        ),
    ];

    let keys = db
        .run_in_connection(async move |conn| Ok(Exercise::get_keys_by_names(conn, &pairs).await?))
        .await
        .unwrap();

    assert_eq!(
        keys,
        HashMap::from([
            (
                ("BENCH_PRESS".to_string(), "BARBELL_BENCH_PRESS".to_string()),
                BENCH
            ),
            (
                ("HYPEREXTENSION".to_string(), String::new()),
                (HYPEREXTENSION, GENERIC_EXERCISE_ID)
            ),
        ])
    );
}

#[tokio::test]
async fn connect_edits_replace_what_the_file_has() {
    let db = common::test_db().await;
    let mut activity = common::activity(1);
    activity.steps = vec![
        common::set(1, 0, BENCH, 8, 60.0),
        common::set(1, 1, BENCH, 8, 60.0),
        common::set(1, 2, BENCH, 15, 0.0),
    ];
    let edits = ConnectActivityEdits {
        notes: Some("Edited".to_string()),
        location: None,
        rpe: Some(7),
        feeling: Some(2),
        sets: vec![
            // Unknown exercise: reps still apply, weight not given keeps the file's
            ConnectSetEdit {
                weight: None,
                ..set_edit(0, "BENCH_PRESS", Some("NOT_AN_EXERCISE"), 10, None)
            },
            set_edit(
                1,
                "CURL",
                Some("STANDING_EZ_BAR_BICEPS_CURL"),
                12,
                Some(320),
            ),
            set_edit(2, "HYPEREXTENSION", None, 15, None),
            // Not in the file
            set_edit(
                9,
                "CURL",
                Some("STANDING_EZ_BAR_BICEPS_CURL"),
                12,
                Some(320),
            ),
        ],
    };

    let activity = db
        .run_in_connection(async move |conn| {
            apply_connect_edits(conn, &mut activity, &edits).await?;
            Ok(activity)
        })
        .await
        .unwrap();

    let steps: Vec<_> = activity
        .steps
        .iter()
        .map(|s| (s.idx, s.ex_cat.zip(s.ex_id), s.reps, s.weight))
        .collect();
    assert_eq!(
        steps,
        [
            (0, Some(BENCH), Some(10), Some(600)),
            (1, Some(EZ_CURL), Some(12), Some(320)),
            (
                2,
                Some((HYPEREXTENSION, GENERIC_EXERCISE_ID)),
                Some(15),
                Some(0)
            ),
        ]
    );
    assert_eq!(activity.notes.as_deref(), Some("Edited"));
    assert_eq!((activity.rpe, activity.feeling), (Some(7), Some(2)));
}

#[tokio::test]
async fn imported_activities_get_their_connect_edits_before_records() {
    let db = common::test_db().await;
    let mut activity = common::activity(1);
    activity.steps = vec![common::set(1, 0, BENCH, 8, 60.0)];
    let parsed = ParsedFiles {
        activities: vec![activity, common::activity(2)],
        connect_edits: HashMap::from([(
            1,
            ConnectActivityEdits {
                notes: Some("From Connect".to_string()),
                sets: vec![set_edit(
                    0,
                    "BENCH_PRESS",
                    Some("BARBELL_BENCH_PRESS"),
                    8,
                    Some(1000),
                )],
                ..Default::default()
            },
        )]),
        ..Default::default()
    };

    db.run_in_transaction(async move |tx| Ok(import_file_list(tx, parsed).await?))
        .await
        .unwrap();

    let sets = ActivityStepRepository::select().fetch(&db).await.unwrap();
    let sets: Vec<_> = sets.iter().map(|s| (s.activity, s.weight, s.pr)).collect();
    assert_eq!(sets, [(1, Some(1000), true)]);

    let mut activities = ActivityRepository::select().fetch(&db).await.unwrap();
    activities.sort_by_key(|a| a.date);
    let notes: Vec<_> = activities.iter().map(|a| a.notes.as_deref()).collect();
    assert_eq!(notes, [Some("From Connect"), None]);
}

#[test]
fn edits_bring_the_place_name_unless_blank() {
    let location = |name: &str| {
        let details: ActivityDetails =
            serde_json::from_value(json!({ "activityId": 1, "locationName": name })).unwrap();
        activity_edits(Some(&details), None).location
    };

    assert_eq!(location(" Granada ").as_deref(), Some("Granada"));
    assert_eq!(location("  "), None);
}

#[tokio::test]
async fn only_unnamed_activities_with_gps_are_named_after_their_place() {
    let db = common::test_db().await;
    let activity = |name: &str, gps: bool| {
        let mut activity = common::activity(1);
        activity.name = name.to_string();
        let mut data = common::additional_data(1);
        data.coordinates = gps.then(|| vec![0; 8]);
        activity.data = Some(data);
        activity
    };
    let activities = vec![
        activity("", true),
        activity("", false),
        activity("Full Body A", true),
    ];

    let names = db
        .run_in_connection(async move |conn| {
            let edits = ConnectActivityEdits {
                location: Some("Granada".to_string()),
                ..Default::default()
            };
            let mut names = Vec::new();
            for mut activity in activities {
                apply_connect_edits(conn, &mut activity, &edits).await?;
                names.push(activity.name);
            }
            Ok(names)
        })
        .await
        .unwrap();

    assert_eq!(names, ["Granada", "", "Full Body A"]);
}

fn step(
    idx: u8,
    kind: StepType,
    key: Option<(u16, u16)>,
    reps: Option<u16>,
    weight: Option<f32>,
    duration: Option<u32>,
) -> ActivityStepDto {
    ActivityStepDto {
        ex_cat: key.map(|k| k.0),
        ex_id: key.map(|k| k.1),
        idx,
        reps,
        reps_ref: None,
        weight,
        weight_ref: None,
        pr: false,
        was_pr: false,
        intensity: None,
        performance: None,
        kind,
        duration,
        duration_ref: None,
        start_offset: None,
    }
}

#[test]
fn sets_sent_to_connect_carry_their_local_start() {
    use chrono::{Local, TimeZone};

    let mut active = step(0, StepType::Exercise, None, Some(10), None, Some(40));
    active.start_offset = Some(30);
    let mut rest = step(1, StepType::Rest, None, None, None, Some(90));
    rest.start_offset = Some(70);
    let unknown = step(2, StepType::Exercise, None, Some(8), None, Some(40));
    let start = 1_800_000_000;

    let sets = build_exercise_sets(42, start, &[active, rest, unknown], &HashMap::new());

    let local = |offset: u32| {
        Local
            .timestamp_opt(i64::from(start + offset), 0)
            .unwrap()
            .format("%Y-%m-%dT%H:%M:%S.0")
            .to_string()
    };
    let sent: Vec<_> = sets
        .exercise_sets
        .iter()
        .map(|s| s.start_time.clone())
        .collect();
    assert_eq!(sent, [Some(local(30)), Some(local(70)), None]);
}

#[test]
fn sets_sent_to_connect_replace_them_with_the_local_ones() {
    let names = HashMap::from([
        (
            BENCH,
            ("BENCH_PRESS".to_string(), "BARBELL_BENCH_PRESS".to_string()),
        ),
        (EZ_CURL, ("CURL".to_string(), String::new())),
    ]);
    let steps = [
        step(2, StepType::Rest, None, None, None, Some(90)),
        step(
            0,
            StepType::Warmup,
            Some(BENCH),
            Some(10),
            Some(20.0),
            Some(30),
        ),
        step(
            1,
            StepType::Exercise,
            Some(BENCH),
            Some(8),
            Some(62.5),
            None,
        ),
        step(
            3,
            StepType::Exercise,
            Some(EZ_CURL),
            Some(12),
            None,
            Some(40),
        ),
        step(
            4,
            StepType::Exercise,
            Some((99, 99)),
            Some(5),
            Some(10.0),
            None,
        ),
    ];

    let sets = build_exercise_sets(42, 1_000_000, &steps, &names);

    assert_eq!(sets.activity_id, 42);
    let sent = &sets.exercise_sets;
    assert_eq!(
        sent.iter().map(|s| s.message_index).collect::<Vec<_>>(),
        (0..5).map(Some).collect::<Vec<_>>()
    );
    assert_eq!(sent[0].set_type, ExerciseSetType::Active);
    assert_eq!(sent[0].weight, Some(20000.0));
    assert_eq!(sent[0].duration, Some(30.0));
    assert_eq!(sent[1].weight, Some(62500.0));
    assert_eq!(sent[1].repetition_count, Some(8));
    assert_eq!(
        sent[1].exercises,
        vec![ExerciseCandidate {
            category: "BENCH_PRESS".to_string(),
            name: Some("BARBELL_BENCH_PRESS".to_string()),
            probability: 100.0,
        }]
    );
    assert_eq!(sent[2].set_type, ExerciseSetType::Rest);
    assert_eq!(sent[2].duration, Some(90.0));
    assert!(sent[2].exercises.is_empty());
    assert_eq!((sent[2].repetition_count, sent[2].weight), (None, None));
    assert_eq!(sent[3].exercises[0].name, None);
    assert!(sent[4].exercises.is_empty());
    assert!(sent.iter().all(|s| s.start_time.is_none()));

    let json = serde_json::to_value(&sets).unwrap();
    let mut keys: Vec<&String> = json.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["activityId", "exerciseSets"]);
    assert_eq!(
        json["exerciseSets"][0]["startTime"],
        serde_json::Value::Null
    );
}
