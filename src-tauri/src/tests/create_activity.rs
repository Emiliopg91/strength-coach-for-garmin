use std::sync::RwLock;

use rusqlite_orm::{dao::Repository, database::DatabasePool};
use rustyfit::profile::typedef::Intensity;

use crate::{
    MtpLock, SettingsLock,
    dao::{
        activities::Activity,
        workouts::{
            Workout, WorkoutRepository,
            planning::{WorkoutPlanning, WorkoutPlanningRepository},
            step::{StepType, WorkoutStep},
        },
    },
    dto::{
        activities::{NewActivity, NewActivitySet},
        app::Settings,
    },
    garmin::mtp::MtpClient,
    logic::activities::{
        create_activity, get_activity_draft, get_workout_draft, helpers::create::invalid_reason,
    },
    logic::workouts::get_workout_list,
    tests::common,
    utils::{time::local_midnight, weight::from_kg},
};

const BENCH: (u16, u16) = (0, 1);
const START: u32 = 1_700_000_000;

async fn settings(db: &DatabasePool) -> SettingsLock {
    SettingsLock::new(RwLock::new(Settings::load(db).await))
}

async fn create(db: &DatabasePool, activity: NewActivity) -> Result<(), String> {
    create_activity(
        db,
        &settings(db).await,
        &common::offline_connect(),
        &MtpLock::new(tokio::sync::Mutex::new(MtpClient::default())),
        &common::mock_handle(),
        activity,
    )
    .await
}

fn set(reps: u16, weight: f32) -> NewActivitySet {
    NewActivitySet {
        ex_cat: Some(BENCH.0),
        ex_id: Some(BENCH.1),
        kind: StepType::Exercise,
        reps,
        reps_ref: None,
        weight,
        weight_ref: None,
        duration: None,
        duration_ref: None,
    }
}

fn rest(duration: Option<u32>) -> NewActivitySet {
    NewActivitySet {
        ex_cat: None,
        ex_id: None,
        kind: StepType::Rest,
        duration,
        ..set(0, 0.0)
    }
}

fn new_activity(sets: Vec<NewActivitySet>) -> NewActivity {
    NewActivity {
        name: "Push".to_string(),
        workout: None,
        timestamp: START,
        duration: 3600,
        rpe: Some(8),
        feeling: Some(3),
        notes: Some(" ".to_string()),
        sets,
    }
}

fn active(idx: u16, weight: f32, reps: Option<u16>, time: Option<u32>) -> WorkoutStep {
    WorkoutStep::active(
        0,
        idx,
        Intensity::ACTIVE,
        Some(BENCH),
        from_kg(weight),
        reps,
        time,
        None,
    )
}

async fn store_workout(db: &DatabasePool, steps: Vec<WorkoutStep>) -> u16 {
    db.run_in_transaction(async move |tx| {
        let mut workout = Workout {
            id: 0,
            name: "Push".to_string(),
            enabled: true,
            notes: None,
            connect_id: None,
            connect_created_time: None,
            steps: Vec::new(),
            progression: true,
            auto_notes: false,
            deleted: false,
        };
        WorkoutRepository::insert()
            .item(&mut workout)
            .execute_in(tx)
            .await?;
        let mut steps = steps;
        for step in &mut steps {
            step.workout = workout.id;
        }
        WorkoutStep::insert_all(tx, &mut steps).await?;
        Ok(workout.id)
    })
    .await
    .unwrap()
}

async fn stored(db: &DatabasePool, date: u32) -> Activity {
    db.run_in_connection(async move |conn| Ok(Activity::get_full(conn, date).await?))
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn workout_draft_unrolls_nested_repeats_with_their_rests() {
    let db = common::test_db().await;
    let id = store_workout(
        &db,
        vec![
            // A warm-up without exercise
            WorkoutStep::active(0, 0, Intensity::WARMUP, None, 0, None, Some(300), None),
            active(1, 60.0, Some(8), None),
            WorkoutStep::rest(0, 2, Some(90), None),
            WorkoutStep::repeat(0, 3, 1, 2),
            active(4, 0.0, None, Some(45)),
            WorkoutStep::repeat(0, 5, 1, 2),
        ],
    )
    .await;

    let draft = get_workout_draft(&db, &settings(&db).await, id)
        .await
        .unwrap();

    assert_eq!((draft.name.as_str(), draft.workout), ("Push", Some(id)));
    let sets: Vec<_> = draft
        .sets
        .iter()
        .map(|s| (s.kind.clone(), s.reps, s.weight, s.duration))
        .collect();
    let bench = (StepType::Exercise, 8, 60.0, None);
    let rest = (StepType::Rest, 0, 0.0, Some(90));
    let block = [
        bench.clone(),
        rest.clone(),
        bench,
        rest,
        (StepType::Exercise, 0, 0.0, Some(45)),
    ];
    assert_eq!(sets[0], (StepType::Warmup, 0, 0.0, Some(300)));
    assert_eq!(sets[1..], [block.clone(), block].concat());
    assert_eq!(draft.sets[1].reps_ref, Some(8));
    assert_eq!(draft.sets[1].weight_ref, Some(60.0));
    assert_eq!(draft.sets[5].weight_ref, None);
}

#[tokio::test]
async fn activity_draft_copies_the_rests_and_the_sets_without_their_times() {
    let db = common::test_db().await;
    db.run_in_transaction(async move |tx| {
        let mut activity = common::activity(START);
        let mut done = common::set(START, 0, BENCH, 8, 62.5);
        done.duration = Some(30);
        let mut rest = common::set(START, 1, BENCH, 0, 0.0);
        rest.kind = StepType::Rest;
        (rest.ex_cat, rest.ex_id, rest.duration) = (None, None, Some(95));
        activity.steps = vec![done, rest];
        common::insert_activity(tx, activity).await;
        Ok(())
    })
    .await
    .unwrap();

    let draft = get_activity_draft(&db, &settings(&db).await, START)
        .await
        .unwrap();

    assert_eq!(draft.sets, vec![set(8, 62.5), rest(Some(95))]);
}

#[tokio::test]
async fn created_activity_is_stored_with_its_records_and_fulfils_the_plan() {
    let db = common::test_db().await;
    let workout = store_workout(&db, vec![active(0, 60.0, Some(8), None)]).await;
    let day = local_midnight(i64::from(START)).unwrap();
    db.run_in_connection(async move |conn| {
        WorkoutPlanningRepository::insert()
            .item(&mut WorkoutPlanning {
                date: day,
                workout,
                activity: None,
                connect_id: None,
                deleted: false,
                workout_obj: None,
            })
            .execute_in(conn)
            .await?;
        Ok(())
    })
    .await
    .unwrap();

    let mut activity = new_activity(vec![set(8, 60.0), rest(Some(90)), set(8, 62.5)]);
    activity.workout = Some(workout);
    create(&db, activity).await.unwrap();

    let activity = stored(&db, START).await;
    assert_eq!(activity.name, "Push");
    assert_eq!((activity.timer_time, activity.rpe), (3600, Some(8)));
    assert_eq!((activity.notes, activity.device), (None, None));
    let mut steps = activity.steps;
    steps.sort_by_key(|s| s.idx);
    assert_eq!(
        steps
            .iter()
            .map(|s| (s.reps, s.weight, s.duration, s.pr))
            .collect::<Vec<_>>(),
        [
            (Some(8), Some(600), None, false),
            (None, None, Some(90), false),
            (Some(8), Some(625), None, true)
        ]
    );
    let plans = db
        .run_in_connection(async move |conn| Ok(WorkoutPlanning::get_all(conn).await?))
        .await
        .unwrap();
    assert_eq!(plans[0].activity, Some(START));
}

#[tokio::test]
async fn activities_without_load_are_left_out_of_the_average_of_the_workout() {
    let db = common::test_db().await;
    let workout = store_workout(&db, vec![active(0, 60.0, Some(8), None)]).await;
    db.run_in_transaction(async move |tx| {
        let mut measured = common::activity(START - 86_400);
        measured.workout = Some(workout);
        common::insert_activity(tx, measured).await;
        Ok(())
    })
    .await
    .unwrap();
    let mut by_hand = new_activity(vec![set(8, 60.0)]);
    by_hand.workout = Some(workout);
    create(&db, by_hand).await.unwrap();

    let listed = get_workout_list(&db, &settings(&db).await).await.unwrap();

    let item = listed.iter().find(|w| w.id == workout).unwrap();
    assert_eq!((item.activities, item.load_activities), (2, 1));
    assert_eq!(item.avg_load, 80.0);
}

#[tokio::test]
async fn activity_with_the_start_of_another_is_rejected() {
    let db = common::test_db().await;
    create(&db, new_activity(vec![set(8, 60.0)])).await.unwrap();

    assert!(
        create(&db, new_activity(vec![set(1, 100.0)]))
            .await
            .is_err()
    );

    assert_eq!(stored(&db, START).await.steps[0].weight, Some(600));
}

#[test]
fn incomplete_or_future_activities_are_invalid() {
    let now = i64::from(START);
    let valid = new_activity(vec![set(8, 60.0)]);
    assert_eq!(invalid_reason(&valid, now), None);
    let mut warmup = rest(None);
    warmup.kind = StepType::Warmup;
    let with_rests = new_activity(vec![warmup, set(8, 60.0), rest(None)]);
    assert_eq!(invalid_reason(&with_rests, now), None);
    assert_eq!(
        invalid_reason(&valid, now - 1),
        Some("new_activity_in_future")
    );

    let mut unknown = set(8, 60.0);
    unknown.ex_id = None;
    let mut no_duration = valid.clone();
    no_duration.duration = 0;
    let mut no_name = valid.clone();
    no_name.name = " ".to_string();
    for activity in [
        new_activity(vec![]),
        new_activity(vec![set(0, 60.0)]),
        new_activity(vec![unknown]),
        new_activity(vec![rest(Some(90))]),
        new_activity(vec![set(8, 60.0); 256]),
        no_duration,
        no_name,
    ] {
        assert_eq!(
            invalid_reason(&activity, now),
            Some("new_activity_incomplete")
        );
    }
}
