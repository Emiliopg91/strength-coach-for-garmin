use std::collections::BTreeSet;

use chrono::NaiveDate;
use serde_json::{Value, json};

use crate::utils::weight::from_kg;
use crate::{
    dao::{
        activities::{Activity, StoredActivities},
        exercises::{Exercise, GENERIC_EXERCISE_ID, category::ExerciseCategory},
        user::{Gender, WeightUnit},
        workouts::{
            Workout,
            step::{StepType, WorkoutStep},
        },
    },
    dto::connect::{self, ConnectWorkout},
    dto::user::UserData,
    garmin::connect::{
        activities::{
            ActivityEffort, activity_search_range, effort_summary, take_activity_locations,
        },
        client::{
            ActivitySummary, ExerciseSetType, ExerciseSets, ScheduledWorkout, UploadResponse,
            UserSettings, WorkoutSchedule, WorkoutScheduleExport, WorkoutScheduleRequest,
            api::workout_schedule_path,
            models::{ActivityDescriptionUpdate, ActivityEffortSummary, ActivityEffortUpdate},
        },
        workouts::next_schedule_window,
    },
    logic::garmin::helpers::connect::activities::activities_to_download,
    tests::common,
};

fn step(idx: u16, kind: StepType) -> WorkoutStep {
    WorkoutStep {
        workout: 0,
        idx,
        kind,
        ex_cat: None,
        ex_id: None,
        reps: None,
        weight: None,
        one_rm_pct: None,
        time: None,
        begin_idx: None,
        notes: None,
        exercise: None,
    }
}

fn exercise_step(idx: u16) -> WorkoutStep {
    WorkoutStep {
        ex_cat: Some(0),
        ex_id: Some(1),
        exercise: Some(Exercise {
            category: 0,
            id: 1,
            unilateral: false,
            progression: true,
            reps: "8-10-12".to_string(),
            weight: 25,
            notes: None,
            name: "BARBELL_BENCH_PRESS".to_string(),
            dismissed_progression: None,
            exercise_category: Some(ExerciseCategory {
                id: 0,
                name: "BENCH_PRESS".to_string(),
            }),
            muscles: Vec::new(),
        }),
        ..step(idx, StepType::Exercise)
    }
}

fn reps(idx: u16, reps: u16, weight: Option<f32>) -> WorkoutStep {
    WorkoutStep {
        reps: Some(Some(reps)),
        weight: weight.map(from_kg),
        ..exercise_step(idx)
    }
}

fn rest(idx: u16, time: Option<u32>) -> WorkoutStep {
    WorkoutStep {
        time: Some(time),
        ..step(idx, StepType::Rest)
    }
}

fn repeat(idx: u16, begin_idx: u16, iterations: u16) -> WorkoutStep {
    WorkoutStep {
        reps: Some(Some(iterations)),
        begin_idx: Some(begin_idx),
        ..step(idx, StepType::Repeat)
    }
}

fn steps_json(steps: &[WorkoutStep]) -> Value {
    steps_json_in(steps, WeightUnit::Kilograms)
}

fn steps_json_in(steps: &[WorkoutStep], weight_unit: WeightUnit) -> Value {
    serde_json::to_value(connect::WorkoutStep::from_workout(steps, weight_unit, true)).unwrap()
}

/// `(stepOrder, childStepId)` of every step, depth-first, as Connect expects them
fn orders(steps: &Value) -> Vec<(u64, Option<u64>)> {
    let mut res = Vec::new();
    for step in steps.as_array().unwrap() {
        res.push((
            step["stepOrder"].as_u64().unwrap(),
            step["childStepId"].as_u64(),
        ));
        if step["type"] == "RepeatGroupDTO" {
            res.extend(orders(&step["workoutSteps"]));
        }
    }
    res
}

#[test]
fn exercise_with_reps_and_weight() {
    let mut step = reps(0, 10, Some(60.0));
    step.notes = Some("Slow eccentric".to_string());
    let json = steps_json(&[step]);

    assert_eq!(
        json[0],
        json!({
            "type": "ExecutableStepDTO",
            "stepOrder": 1,
            "stepType": { "stepTypeId": 3, "stepTypeKey": "interval" },
            "endCondition": { "conditionTypeId": 10, "conditionTypeKey": "reps" },
            "endConditionValue": 10.0,
            "category": "BENCH_PRESS",
            "exerciseName": "BARBELL_BENCH_PRESS",
            "weightValue": 60.0,
            "weightUnit": { "unitId": 8, "unitKey": "kilogram", "factor": 1000.0 },
            "description": "Slow eccentric",
        })
    );
}

fn with_exercise_notes(mut step: WorkoutStep, notes: &str) -> WorkoutStep {
    step.exercise.as_mut().unwrap().notes = Some(notes.to_string());
    step
}

#[test]
fn active_kinds_map_to_their_connect_step_type() {
    let cases = [
        (StepType::Exercise, 3, "interval"),
        (StepType::Warmup, 1, "warmup"),
        (StepType::Cooldown, 2, "cooldown"),
        (StepType::Recovery, 4, "recovery"),
        (StepType::Other, 7, "other"),
    ];
    for (kind, id, key) in cases {
        let mut step = reps(0, 10, Some(60.0));
        step.kind = kind;
        let json = steps_json(&[step]);

        assert_eq!(
            json[0]["stepType"],
            json!({ "stepTypeId": id, "stepTypeKey": key })
        );
    }
}

#[test]
fn warmup_without_exercise_omits_exercise_fields() {
    let json = steps_json(&[step(0, StepType::Warmup)]);

    assert_eq!(json[0]["stepType"]["stepTypeKey"], "warmup");
    assert!(json[0].get("category").is_none());
    assert!(json[0].get("exerciseName").is_none());
}

#[test]
fn step_without_notes_inherits_exercise_notes() {
    let json = steps_json(&[with_exercise_notes(reps(0, 10, None), "Elbows in")]);

    assert_eq!(json[0]["description"], "Elbows in");
}

#[test]
fn step_without_notes_does_not_inherit_exercise_notes_without_progression() {
    let steps = [with_exercise_notes(reps(0, 10, None), "Elbows in")];
    let json = serde_json::to_value(connect::WorkoutStep::from_workout(
        &steps,
        WeightUnit::Kilograms,
        false,
    ))
    .unwrap();

    assert!(json[0].get("description").is_none());
}

#[test]
fn step_with_empty_notes_inherits_exercise_notes() {
    let mut step = with_exercise_notes(reps(0, 10, None), "Elbows in");
    step.notes = Some(String::new());
    let json = steps_json(&[step]);

    assert_eq!(json[0]["description"], "Elbows in");
}

#[test]
fn step_notes_win_over_exercise_notes() {
    let mut step = with_exercise_notes(reps(0, 10, None), "Elbows in");
    step.notes = Some("Slow eccentric".to_string());
    let json = steps_json(&[step]);

    assert_eq!(json[0]["description"], "Slow eccentric");
}

#[test]
fn step_and_exercise_without_notes_omit_description() {
    let json = steps_json(&[reps(0, 10, None)]);

    assert!(json[0].get("description").is_none());
}

#[test]
fn exercise_without_weight_omits_weight_fields() {
    let json = steps_json(&[reps(0, 12, None)]);

    assert!(json[0].get("weightValue").is_none());
    assert!(json[0].get("weightUnit").is_none());
    assert!(json[0].get("description").is_none());
}

#[test]
fn timed_exercise_ends_on_time_in_seconds() {
    let step = WorkoutStep {
        time: Some(Some(45)),
        ..exercise_step(0)
    };
    let json = steps_json(&[step]);

    assert_eq!(json[0]["endCondition"]["conditionTypeKey"], "time");
    assert_eq!(json[0]["endConditionValue"], 45.0);
}

#[test]
fn time_wins_over_reps_like_the_fit_writer() {
    let step = WorkoutStep {
        time: Some(Some(30)),
        ..reps(0, 10, None)
    };
    let json = steps_json(&[step]);

    assert_eq!(json[0]["endCondition"]["conditionTypeKey"], "time");
    assert_eq!(json[0]["endConditionValue"], 30.0);
}

#[test]
fn weight_is_converted_to_pounds() {
    // What the frontend stores for 135 lb: round(135 / 2.20462, 1)
    let json = steps_json_in(&[reps(0, 10, Some(61.2))], WeightUnit::Pounds);

    assert_eq!(json[0]["weightValue"], 134.9);
    assert_eq!(
        json[0]["weightUnit"],
        json!({ "unitId": 9, "unitKey": "pound", "factor": 453.59237 })
    );
}

#[test]
fn weight_in_kilograms_is_sent_as_is() {
    let json = steps_json(&[reps(0, 10, Some(61.2))]);

    assert_eq!(json[0]["weightValue"], 61.2);
}

#[test]
fn open_exercise_ends_on_lap_button() {
    let json = steps_json(&[exercise_step(0)]);

    assert_eq!(json[0]["endCondition"]["conditionTypeKey"], "lap.button");
    assert!(json[0].get("endConditionValue").is_none());
}

#[test]
fn rest_with_and_without_time() {
    let json = steps_json(&[rest(0, Some(90)), rest(1, None)]);

    assert_eq!(json[0]["stepType"]["stepTypeKey"], "rest");
    assert_eq!(json[0]["endCondition"]["conditionTypeKey"], "time");
    assert_eq!(json[0]["endConditionValue"], 90.0);
    assert!(json[0].get("category").is_none());
    assert!(json[0].get("exerciseName").is_none());

    assert_eq!(json[1]["endCondition"]["conditionTypeKey"], "lap.button");
    assert!(json[1].get("endConditionValue").is_none());
}

#[test]
fn flat_steps_are_numbered_in_order_without_parent() {
    let json = steps_json(&[
        reps(0, 10, Some(60.0)),
        rest(1, Some(90)),
        reps(2, 8, Some(65.0)),
    ]);

    assert_eq!(orders(&json), vec![(1, None), (2, None), (3, None)]);
    assert_eq!(json[2]["weightValue"], 65.0);
}

#[test]
fn repeat_group_wraps_its_range() {
    let json = steps_json(&[reps(0, 10, Some(60.0)), rest(1, Some(90)), repeat(2, 0, 3)]);

    assert_eq!(json.as_array().unwrap().len(), 1);
    let group = &json[0];
    assert_eq!(group["type"], "RepeatGroupDTO");
    assert_eq!(group["stepType"]["stepTypeKey"], "repeat");
    assert_eq!(group["endCondition"]["conditionTypeKey"], "iterations");
    assert_eq!(group["endConditionValue"], 3.0);
    assert_eq!(group["numberOfIterations"], 3);
    assert_eq!(group["smartRepeat"], false);

    let children = group["workoutSteps"].as_array().unwrap();
    assert_eq!(children.len(), 2);
    assert_eq!(children[0]["stepType"]["stepTypeKey"], "interval");
    assert_eq!(children[1]["stepType"]["stepTypeKey"], "rest");

    // The group goes before its children, which point to its own childStepId
    assert_eq!(
        orders(&json),
        vec![(1, Some(1)), (2, Some(1)), (3, Some(1))]
    );
}

#[test]
fn steps_around_a_repeat_keep_their_place() {
    let json = steps_json(&[
        reps(0, 15, None),
        reps(1, 10, Some(60.0)),
        rest(2, Some(90)),
        repeat(3, 1, 4),
        rest(4, None),
    ]);

    let top = json.as_array().unwrap();
    assert_eq!(top.len(), 3);
    assert_eq!(top[0]["type"], "ExecutableStepDTO");
    assert_eq!(top[1]["type"], "RepeatGroupDTO");
    assert_eq!(top[2]["stepType"]["stepTypeKey"], "rest");
    assert_eq!(top[1]["workoutSteps"].as_array().unwrap().len(), 2);

    assert_eq!(
        orders(&json),
        vec![
            (1, None),
            (2, Some(1)),
            (3, Some(1)),
            (4, Some(1)),
            (5, None)
        ]
    );
}

#[test]
fn sibling_repeats_get_their_own_child_step_id() {
    let json = steps_json(&[
        reps(0, 10, Some(60.0)),
        repeat(1, 0, 3),
        reps(2, 12, Some(20.0)),
        repeat(3, 2, 2),
    ]);

    assert_eq!(
        orders(&json),
        vec![(1, Some(1)), (2, Some(1)), (3, Some(2)), (4, Some(2))]
    );
}

#[test]
fn nested_repeats_are_numbered_depth_first() {
    // 0 | outer x3 [ inner x2 [ 1, 2 ], 4 ]
    let json = steps_json(&[
        reps(0, 15, None),
        reps(1, 10, Some(60.0)),
        rest(2, Some(60)),
        repeat(3, 1, 2),
        reps(4, 12, Some(20.0)),
        repeat(5, 1, 3),
    ]);

    let top = json.as_array().unwrap();
    assert_eq!(top.len(), 2);
    let outer = &top[1];
    assert_eq!(outer["numberOfIterations"], 3);
    let outer_children = outer["workoutSteps"].as_array().unwrap();
    assert_eq!(outer_children.len(), 2);
    assert_eq!(outer_children[0]["type"], "RepeatGroupDTO");
    assert_eq!(outer_children[0]["numberOfIterations"], 2);
    assert_eq!(
        outer_children[0]["workoutSteps"].as_array().unwrap().len(),
        2
    );

    assert_eq!(
        orders(&json),
        vec![
            (1, None),
            (2, Some(1)),
            (3, Some(2)),
            (4, Some(2)),
            (5, Some(2)),
            (6, Some(1)),
        ]
    );
}

#[test]
fn workout_envelope() {
    let workout = Workout {
        id: 0,
        name: "Push".to_string(),
        enabled: true,
        notes: Some("Chest day".to_string()),
        connect_id: Some("123456".to_string()),
        connect_created_time: None,
        steps: vec![reps(0, 10, Some(60.0))],
        progression: true,
        auto_notes: true,
        deleted: false,
    };
    let json = serde_json::to_value(ConnectWorkout::from(&workout, WeightUnit::Kilograms)).unwrap();

    let strength = json!({ "sportTypeId": 5, "sportTypeKey": "strength_training" });
    assert_eq!(json["workoutId"], 123456);
    assert_eq!(json["workoutName"], "Push");
    assert_eq!(json["description"], "Chest day");
    assert_eq!(json["sportType"], strength);
    let segments = json["workoutSegments"].as_array().unwrap();
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0]["segmentOrder"], 1);
    assert_eq!(segments[0]["sportType"], strength);
    assert_eq!(segments[0]["workoutSteps"].as_array().unwrap().len(), 1);
}

#[test]
fn new_workout_omits_id_and_description() {
    let workout = Workout {
        id: 0,
        name: "Pull".to_string(),
        enabled: true,
        notes: None,
        connect_id: None,
        connect_created_time: None,
        steps: Vec::new(),
        progression: true,
        auto_notes: true,
        deleted: false,
    };
    let json = serde_json::to_value(ConnectWorkout::from(&workout, WeightUnit::Kilograms)).unwrap();

    assert!(json.get("workoutId").is_none());
    assert!(json.get("description").is_none());
}

fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

#[tokio::test]
async fn step_exercises_are_filled_with_their_category() {
    let db = common::test_db().await;
    let mut steps = vec![
        WorkoutStep {
            ex_cat: Some(0),
            ex_id: Some(1),
            ..step(0, StepType::Exercise)
        },
        step(1, StepType::Rest),
        WorkoutStep {
            ex_cat: Some(0),
            ex_id: Some(1),
            ..step(2, StepType::Exercise)
        },
    ];

    let steps = db
        .run_in_connection(async move |conn| {
            WorkoutStep::fill_exercises(conn, &mut steps).await?;
            Ok(steps)
        })
        .await
        .unwrap();

    for idx in [0, 2] {
        let exercise = steps[idx].exercise.as_ref().expect("exercise filled");
        assert_eq!((exercise.category, exercise.id), (0, 1));
        assert_eq!(exercise.exercise_category.as_ref().map(|c| c.id), Some(0));
    }
    assert!(steps[1].exercise.is_none());
}

fn exercise_sets_fixture() -> String {
    std::fs::read_to_string(format!(
        "{}/src/tests/fixtures/exercise_sets.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn exercise_sets_round_trip_untouched() {
    let json = exercise_sets_fixture();

    let sets: ExerciseSets = serde_json::from_str(&json).unwrap();

    let original: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(serde_json::to_value(&sets).unwrap(), original);
}

#[test]
fn exercise_sets_expose_the_modelled_fields() {
    let sets: ExerciseSets = serde_json::from_str(&exercise_sets_fixture()).unwrap();

    assert_eq!(sets.activity_id, 25017923159);
    assert_eq!(sets.exercise_sets.len(), 45);

    let deadlift = &sets.exercise_sets[2];
    assert_eq!(deadlift.set_type, ExerciseSetType::Active);
    assert_eq!(deadlift.repetition_count, Some(8));
    assert_eq!(deadlift.weight, Some(76000.0));
    assert_eq!(deadlift.message_index, Some(2));
    assert_eq!(deadlift.wkt_step_index, Some(3));
    assert_eq!(deadlift.exercises[0].category, "DEADLIFT");
    assert_eq!(
        deadlift.exercises[0].name.as_deref(),
        Some("BARBELL_DEADLIFT")
    );

    let last = sets.exercise_sets.last().unwrap();
    assert_eq!(last.set_type, ExerciseSetType::Rest);
    assert_eq!(last.exercises, []);
    assert_eq!(last.wkt_step_index, None);
}

#[test]
fn unknown_set_type_is_kept_as_it_came() {
    let json = json!({
        "activityId": 1,
        "exerciseSets": [{
            "exercises": [], "duration": 10.0, "repetitionCount": null, "weight": null,
            "setType": "WARMUP", "startTime": null, "wktStepIndex": null, "messageIndex": 0
        }]
    });

    let sets: ExerciseSets = serde_json::from_value(json.clone()).unwrap();

    assert_eq!(
        sets.exercise_sets[0].set_type,
        ExerciseSetType::Other("WARMUP".to_string())
    );
    assert_eq!(serde_json::to_value(&sets).unwrap(), json);
}

#[test]
fn activity_description_update_body() {
    let body = ActivityDescriptionUpdate {
        activity_id: 25017923159,
        description: "Notes",
    };

    assert_eq!(
        serde_json::to_value(&body).unwrap(),
        json!({"activityId": 25017923159_u64, "description": "Notes"})
    );
}

#[test]
fn activity_effort_update_body_only_carries_the_edited_value() {
    let body = |summary_dto| {
        serde_json::to_value(ActivityEffortUpdate {
            activity_id: 25225092358,
            summary_dto,
        })
        .unwrap()
    };

    assert_eq!(
        body(ActivityEffortSummary {
            direct_workout_rpe: Some(Some(50)),
            ..Default::default()
        }),
        json!({"activityId": 25225092358_u64, "summaryDTO": {"directWorkoutRpe": 50}})
    );
    assert_eq!(
        body(ActivityEffortSummary {
            direct_workout_feel: Some(None),
            ..Default::default()
        }),
        json!({"activityId": 25225092358_u64, "summaryDTO": {"directWorkoutFeel": null}})
    );
}

#[test]
fn rpe_and_feeling_go_in_a_single_summary() {
    let summary = effort_summary(&[ActivityEffort::Rpe(Some(7)), ActivityEffort::Feeling(None)]);
    assert_eq!(
        serde_json::to_value(summary).unwrap(),
        json!({"directWorkoutRpe": 70, "directWorkoutFeel": null})
    );
}

#[test]
fn generic_exercise_goes_with_its_category_only() {
    let mut step = exercise_step(0);
    step.ex_id = Some(GENERIC_EXERCISE_ID);
    if let Some(exercise) = step.exercise.as_mut() {
        exercise.id = GENERIC_EXERCISE_ID;
        exercise.name = String::new();
    }
    let json = steps_json(&[step]);

    assert_eq!(json[0]["category"], "BENCH_PRESS");
    assert!(json[0].get("exerciseName").is_none());
}

#[test]
fn workout_schedule_request_sends_the_plain_date() {
    let body = WorkoutScheduleRequest {
        date: day(2026, 11, 20),
    };

    assert_eq!(
        serde_json::to_value(&body).unwrap(),
        json!({"date": "2026-11-20"})
    );
}

#[test]
fn workout_schedule_path_is_keyed_by_id() {
    assert_eq!(
        workout_schedule_path(1400000123),
        "/workout-service/schedule/1400000123"
    );
}

#[test]
fn workout_schedule_response_is_parsed() {
    let json = r#"{"workoutScheduleId": 1650000001, "calendarDate": "2026-11-20", "ownerId": 1,
        "workout": {"workoutId": 1400000123, "workoutName": "Push", "sportType": {}}}"#;

    assert_eq!(
        serde_json::from_str::<WorkoutSchedule>(json).unwrap(),
        WorkoutSchedule {
            workout_schedule_id: 1650000001,
            calendar_date: day(2026, 11, 20),
            workout: Some(ScheduledWorkout {
                workout_id: 1400000123,
                workout_name: Some("Push".to_string()),
            }),
        }
    );
}

#[test]
fn empty_workout_schedule_export_is_parsed() {
    let json = r#"{"workoutScheduleDTOList": [], "startCalendarDate": "2026-11-13",
        "endCalendarDate": "2026-12-13", "numberOfWorkouts": 0, "timeZoneOffsetInMins": 720,
        "trainingPlanMetaDataList": null}"#;

    let export: WorkoutScheduleExport = serde_json::from_str(json).unwrap();

    assert_eq!(export.workout_schedules, []);
    assert_eq!(export.start_calendar_date, day(2026, 11, 13));
    assert_eq!(export.end_calendar_date, day(2026, 12, 13));
}

#[test]
fn workout_schedule_export_lists_its_schedules() {
    let json = r#"{"workoutScheduleDTOList": [
            {"workoutScheduleId": 1, "calendarDate": "2026-11-14", "workout": {"workoutId": 10}},
            {"workoutScheduleId": 2, "calendarDate": "2026-11-16"}
        ], "startCalendarDate": "2026-11-13", "endCalendarDate": "2026-12-13"}"#;

    let export: WorkoutScheduleExport = serde_json::from_str(json).unwrap();

    let ids: Vec<_> = export
        .workout_schedules
        .iter()
        .map(|s| {
            (
                s.workout_schedule_id,
                s.workout.as_ref().map(|w| w.workout_id),
            )
        })
        .collect();
    assert_eq!(ids, [(1, Some(10)), (2, None)]);
}

#[test]
fn schedule_window_with_workouts_is_followed_by_the_next_day() {
    let json = r#"{"workoutScheduleDTOList": [{"workoutScheduleId": 1, "calendarDate": "2026-11-14"}],
        "startCalendarDate": "2026-11-13", "endCalendarDate": "2026-12-13"}"#;

    let window: WorkoutScheduleExport = serde_json::from_str(json).unwrap();

    assert_eq!(next_schedule_window(&window), Some(day(2026, 12, 14)));
}

#[test]
fn empty_schedule_window_ends_the_listing() {
    let json = r#"{"workoutScheduleDTOList": [], "startCalendarDate": "2026-11-13",
        "endCalendarDate": "2026-12-13"}"#;

    let window: WorkoutScheduleExport = serde_json::from_str(json).unwrap();

    assert_eq!(next_schedule_window(&window), None);
}

#[test]
fn schedule_window_going_backwards_ends_the_listing() {
    let json = r#"{"workoutScheduleDTOList": [{"workoutScheduleId": 1, "calendarDate": "2026-11-14"}],
        "startCalendarDate": "2026-11-13", "endCalendarDate": "2026-11-12"}"#;

    let window: WorkoutScheduleExport = serde_json::from_str(json).unwrap();

    assert_eq!(next_schedule_window(&window), None);
}

#[test]
fn activity_search_range_widens_the_days_by_one() {
    // 2026-11-15 09:40:58 and 2026-11-18 17:43:37 UTC
    let timestamps = BTreeSet::from([1795023817, 1794735658]);

    assert_eq!(
        activity_search_range(&timestamps),
        Some((day(2026, 11, 14), day(2026, 11, 19)))
    );
    assert_eq!(activity_search_range(&BTreeSet::new()), None);
}

#[test]
fn activity_summary_reads_start_and_location() {
    let json = r#"{"activityId": 25123050853, "startTimeLocal": "2026-11-18 18:43:37",
        "beginTimestamp": 1795023817000, "locationName": "Priego de Córdoba"}"#;

    let activity: ActivitySummary = serde_json::from_str(json).unwrap();

    assert_eq!(activity.begin_timestamp, Some(1795023817000));
    assert_eq!(activity.location_name.as_deref(), Some("Priego de Córdoba"));
}

#[test]
fn activity_locations_are_taken_by_start() {
    let activity = |begin: u64, location: Option<&str>| {
        serde_json::from_value::<ActivitySummary>(json!({
            "activityId": begin,
            "beginTimestamp": begin * 1000,
            "locationName": location,
        }))
        .unwrap()
    };
    let page = [
        activity(400, Some("Elsewhere")),
        activity(300, Some(" Priego de Córdoba ")),
        activity(200, None),
        activity(100, Some("  ")),
    ];
    let mut pending = BTreeSet::from([100, 200, 300, 500]);

    let locations = take_activity_locations(&page, &mut pending);

    assert_eq!(locations, [(300, "Priego de Córdoba".to_string())]);
    // Found without a place are not looked for again; the missing one still is
    assert_eq!(pending, BTreeSet::from([500]));
}

#[test]
fn only_recent_activities_not_stored_are_downloaded() {
    let activity = |id: u64, begin: u64| -> ActivitySummary {
        serde_json::from_value(json!({"activityId": id, "beginTimestamp": begin})).unwrap()
    };
    let recent = [
        activity(1, 1_000_000),
        // Imported from a watch and not linked to Connect
        activity(2, 2_000_000),
        // Its start in Connect doesn't match the stored one
        activity(3, 6_600_000),
    ];
    let stored = StoredActivities {
        dates: [2_000, 3_000, 5_000].into(),
        connect_ids: [3, 5].into(),
    };
    // The last one got stored meanwhile
    let pending = ["9", "1", "5"].map(str::to_string);

    assert_eq!(activities_to_download(&recent, &pending, &stored), [1, 9]);
}

#[tokio::test]
async fn stored_activities_are_known_by_start_and_connect_id() {
    let db = common::test_db().await;
    let stored = db
        .run_in_transaction(async move |tx| {
            common::insert_activity(tx, common::activity(1_000)).await;
            let mut linked = common::activity(2_000);
            linked.connect_id = Some("123".to_string());
            common::insert_activity(tx, linked).await;
            Ok(Activity::get_stored(tx).await?)
        })
        .await
        .unwrap();

    assert_eq!(stored.dates, [1_000, 2_000].into());
    assert_eq!(stored.connect_ids, [123].into());
}

#[test]
fn the_user_settings_tell_the_gender_height_and_birth_date() {
    let settings: UserSettings = serde_json::from_value(json!({
        "userData": {
            "gender": "FEMALE",
            "weight": 61200.0,
            "height": 164.6,
            "birthDate": "1991-08-27"
        },
        "userSleep": {}
    }))
    .unwrap();
    assert_eq!(
        UserData::from(settings.user_data),
        UserData {
            daily_activity: Default::default(),
            weight_goal: Default::default(),
            gender: Some(Gender::Female),
            height: Some(165),
            birth_date: Some("1991-08-27".to_string()),
        }
    );

    // Not given
    let settings: UserSettings = serde_json::from_value(json!({
        "userData": { "gender": null, "height": null, "birthDate": null }
    }))
    .unwrap();
    assert!(UserData::from(settings.user_data).is_empty());
}

#[test]
fn upload_response_gives_the_created_activity() {
    let response: UploadResponse = serde_json::from_value(json!({
        "detailedImportResult": {
            "uploadId": 1,
            "successes": [{ "internalId": 123, "externalId": null, "messages": null }],
            "failures": []
        }
    }))
    .unwrap();
    assert_eq!(response.activity_id(), Some(123));
}

#[test]
fn upload_response_of_a_duplicate_gives_the_existing_activity() {
    let response: UploadResponse = serde_json::from_value(json!({
        "detailedImportResult": {
            "successes": [],
            "failures": [{
                "internalId": 456,
                "messages": [{ "code": 202, "content": "Duplicate Activity." }]
            }]
        }
    }))
    .unwrap();
    assert_eq!(response.activity_id(), Some(456));
}

#[test]
fn upload_response_still_processing_gives_no_activity() {
    let response: UploadResponse = serde_json::from_value(json!({
        "detailedImportResult": { "successes": [], "failures": [] }
    }))
    .unwrap();
    assert_eq!(response.activity_id(), None);
}
