use std::collections::HashMap;

use rusqlite_orm::dao::Repository;
use serde_json::json;

use crate::{
    dao::{
        activity::ActivityRepository,
        activity_step::ActivityStepRepository,
        exercise::{Exercise, GENERIC_EXERCISE_ID},
    },
    garmin::connect::{
        ConnectActivityEdits,
        activities::{ConnectSetEdit, activity_edits},
        client::{ActivityDetails, ExerciseSets},
    },
    logic::activities::helpers::{
        connect_edits::apply_connect_edits,
        import::{ParsedFiles, import_file_list},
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
