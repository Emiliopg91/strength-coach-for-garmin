use std::collections::HashSet;

use rusqlite_orm::{dao::Repository, database::DatabasePool, types::where_clause::Where};
use rustyfit::profile::typedef::Intensity;

use crate::{
    dao::{
        exercises::{self, Exercise, ExerciseRepository},
        workouts::{
            Workout, WorkoutRepository,
            device::{
                DeviceStatus, WorkoutDevice, WorkoutDeviceRepository, entity::columns as wd_cols,
            },
            step::{StepType, WorkoutStep, WorkoutStepRepository, entity::columns as step_cols},
        },
    },
    logic::{exercises::helpers::progressions::fetch_progression_suggestion, workouts},
    tests::{
        common,
        plate_notes::{AB_WHEEL, App, CRUNCH, DEADLIFT, HAMMER_CURL, SQUAT},
    },
    utils::{
        constants,
        strength::{estimate_1rm, percent_load, round_down},
        time::now,
        weight::{from_kg, to_kg},
    },
};

const BENCH: (u16, u16) = (0, 1);
const WEEK: u32 = 7 * 24 * 3600;
const NOW: u32 = 100 * WEEK;

#[test]
fn estimate_1rm_matches_the_frontend_formula() {
    assert_eq!(estimate_1rm(100.0, 1, false), 100.0);
    assert_eq!(estimate_1rm(90.0, 5, false), 101.0);
    assert_eq!(estimate_1rm(60.0, 12, false), 84.0);
    // Unilateral sets count half their reps
    assert_eq!(estimate_1rm(90.0, 10, true), 101.0);
    // Beyond 20 reps, estimated as 20
    assert_eq!(estimate_1rm(40.0, 30, false), estimate_1rm(40.0, 20, false));
}

#[test]
fn percent_load_rounds_to_the_increment() {
    // In tenths of a kg: 84 kg to the nearest 2.5 kg
    assert_eq!(percent_load(120.0, 70, 25), 850);
    // 84 kg to the nearest 1.3 kg: 65 x 1.3
    assert_eq!(percent_load(120.0, 70, 13), 845);
    // Without an increment, to 0.5 kg
    assert_eq!(percent_load(101.0, 50, 0), 505);
    assert_eq!(percent_load(101.0, 51, 0), 515);
}

async fn set_increment(db: &DatabasePool, exercise: (u16, u16), increment: f32) {
    db.run_in_transaction(async move |tx| {
        ExerciseRepository::update()
            .set(
                exercises::entity::columns::WEIGHT,
                from_kg(increment).into(),
            )
            .where_(Where::And(vec![
                Where::Eq(exercises::entity::columns::CATEGORY, exercise.0.into()),
                Where::Eq(exercises::entity::columns::ID, exercise.1.into()),
            ]))
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();
}

async fn log_activity(db: &DatabasePool, date: u32, sets: &[(u16, f32)]) {
    let sets = sets.to_vec();
    db.run_in_transaction(async move |tx| {
        let mut activity = common::activity(date);
        activity.steps = sets
            .iter()
            .enumerate()
            .map(|(idx, &(reps, weight))| common::set(date, idx as u8, BENCH, reps, weight))
            .collect();
        common::insert_activity(tx, activity).await;
        Ok(())
    })
    .await
    .unwrap();
}

/// Programs a workout with progression with a step at `pct`% of the 1RM and a fixed one at
/// `fixed` kg, both of 5 reps, already sent to Connect. Returns its id.
async fn program(db: &DatabasePool, pct: u8, fixed: f32) -> u16 {
    db.run_in_transaction(async move |tx| {
        let mut workout = Workout {
            id: 0,
            name: "Percent".to_string(),
            enabled: true,
            notes: None,
            steps: Vec::new(),
            connect_id: None,
            connect_created_time: None,
            progression: true,
            zone: None,
            deleted: false,
        };
        WorkoutRepository::insert()
            .item(&mut workout)
            .execute_in(tx)
            .await?;

        let step = |idx, weight| {
            WorkoutStep::active(
                workout.id,
                idx,
                Intensity::ACTIVE,
                Some(BENCH),
                from_kg(weight),
                Some(5),
                None,
                None,
            )
        };
        let mut percent = step(0, 0.0);
        percent.weight = None;
        percent.one_rm_pct = Some(pct);
        let mut steps = vec![percent, step(1, fixed)];
        WorkoutStep::insert_all(tx, &mut steps).await?;
        WorkoutDevice::set_connect_status(tx, &[workout.id], DeviceStatus::Ok).await?;
        Ok(workout.id)
    })
    .await
    .unwrap()
}

async fn refresh(db: &DatabasePool) -> Vec<u16> {
    db.run_in_transaction(async |tx| {
        let keys: HashSet<(u16, u16)> = [BENCH].into();
        Ok(WorkoutStep::refresh_percent_loads(tx, Some(&keys), NOW, |_, _, _| 0).await?)
    })
    .await
    .unwrap()
}

async fn step_weight(db: &DatabasePool, workout: u16, idx: u16) -> Option<f32> {
    db.run_in_connection(async move |conn| {
        Ok(WorkoutStepRepository::select()
            .where_(Where::And(vec![
                Where::Eq(step_cols::WORKOUT, workout.into()),
                Where::Eq(step_cols::IDX, idx.into()),
            ]))
            .fetch_one_in(conn)
            .await?
            .and_then(|s| s.weight)
            .map(to_kg))
    })
    .await
    .unwrap()
}

async fn connect_pending(db: &DatabasePool, workout: u16) -> bool {
    db.run_in_connection(async move |conn| {
        Ok(WorkoutDeviceRepository::select()
            .where_(Where::And(vec![
                Where::Eq(wd_cols::WORKOUT, workout.into()),
                Where::Eq(wd_cols::DEVICE, constants::CONNECT_DEVICE_SERIAL.into()),
            ]))
            .fetch_one_in(conn)
            .await?
            .is_some_and(|d| d.status == DeviceStatus::PendingUpload))
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn percent_step_resolves_against_the_best_recent_estimate() {
    let db = common::test_db().await;
    set_increment(&db, BENCH, 2.5).await;
    // Out of the window, so its higher estimate is ignored
    log_activity(&db, NOW - 9 * WEEK, &[(1, 140.0)]).await;
    log_activity(&db, NOW - WEEK, &[(1, 120.0), (5, 90.0)]).await;
    let workout = program(&db, 70, 60.0).await;

    assert_eq!(refresh(&db).await, vec![workout]);
    assert_eq!(step_weight(&db, workout, 0).await, Some(85.0));
    // Fixed loads are left alone
    assert_eq!(step_weight(&db, workout, 1).await, Some(60.0));
    assert!(connect_pending(&db, workout).await);
}

#[tokio::test]
async fn unchanged_percent_load_queues_nothing() {
    let db = common::test_db().await;
    set_increment(&db, BENCH, 2.5).await;
    log_activity(&db, NOW - WEEK, &[(1, 120.0)]).await;
    let workout = program(&db, 70, 60.0).await;
    refresh(&db).await;
    db.run_in_connection(async move |conn| {
        Ok(WorkoutDevice::set_connect_status(conn, &[workout], DeviceStatus::Ok).await?)
    })
    .await
    .unwrap();

    assert!(refresh(&db).await.is_empty());
    assert!(!connect_pending(&db, workout).await);
}

#[tokio::test]
async fn percent_step_without_recent_sets_goes_unloaded() {
    let db = common::test_db().await;
    log_activity(&db, NOW - 9 * WEEK, &[(1, 120.0)]).await;
    let workout = program(&db, 70, 60.0).await;

    assert!(refresh(&db).await.is_empty());
    assert_eq!(step_weight(&db, workout, 0).await, None);
}

#[tokio::test]
async fn percent_steps_stay_out_of_the_progression() {
    let db = common::test_db().await;
    set_increment(&db, BENCH, 2.5).await;
    log_activity(&db, NOW - WEEK, &[(12, 100.0), (12, 100.0)]).await;
    let workout = program(&db, 70, 100.0).await;
    refresh(&db).await;
    let resolved = step_weight(&db, workout, 0).await;

    let suggestion = db
        .run_in_connection(async |conn| {
            Ok(fetch_progression_suggestion(conn, BENCH.0, BENCH.1).await?)
        })
        .await
        .unwrap()
        .expect("the fixed step progresses");
    db.run_in_transaction(async move |tx| {
        Ok(WorkoutStep::apply_progression(
            tx,
            BENCH.0,
            BENCH.1,
            suggestion.weight,
            suggestion.reps,
            false,
        )
        .await?)
    })
    .await
    .unwrap();

    assert_eq!(step_weight(&db, workout, 0).await, resolved);
    assert_eq!(
        step_weight(&db, workout, 1).await,
        Some(to_kg(suggestion.weight))
    );
}

#[tokio::test]
async fn unilateral_exercises_estimate_from_half_their_reps() {
    let db = common::test_db().await;
    set_increment(&db, BENCH, 2.5).await;
    // 10 reps: 120 kg estimated bilateral, 101 kg unilateral (5 reps a side)
    log_activity(&db, NOW - WEEK, &[(10, 90.0)]).await;
    let workout = program(&db, 70, 60.0).await;
    refresh(&db).await;
    assert_eq!(step_weight(&db, workout, 0).await, Some(85.0));

    db.run_in_connection(async |conn| {
        Ok(Exercise::set_unilateral(conn, BENCH.0, BENCH.1, true).await?)
    })
    .await
    .unwrap();

    assert_eq!(refresh(&db).await, vec![workout]);
    assert_eq!(step_weight(&db, workout, 0).await, Some(70.0));
}

#[test]
fn round_down_never_goes_below_an_increment() {
    assert_eq!(round_down(849, 25), 825);
    assert_eq!(round_down(850, 25), 850);
    assert_eq!(round_down(12, 25), 25);
    assert_eq!(round_down(504, 0), 500);
}

/// Performs a single rep of each exercise with 100 kg, its 1RM from then on.
async fn lift_100_kg(app: &App, exercises: &[(u16, u16)]) {
    let exercises = exercises.to_vec();
    app.pool
        .run_in_transaction(async move |tx| {
            let date = now() - WEEK;
            let mut activity = common::activity(date);
            activity.steps = exercises
                .iter()
                .enumerate()
                .map(|(idx, &exercise)| common::set(date, idx as u8, exercise, 1, 100.0))
                .collect();
            common::insert_activity(tx, activity).await;
            Ok(())
        })
        .await
        .unwrap();
}

async fn warmup_loads(app: &App, exercise: (u16, u16), pcts: &[u8]) -> Vec<Option<f32>> {
    workouts::get_warmup_loads(
        &app.pool,
        exercise.0,
        exercise.1,
        Some(app.zone),
        pcts.to_vec(),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn warmups_take_the_heaviest_load_up_to_their_percentage() {
    let app = App::new().await;
    lift_100_kg(&app, &[DEADLIFT, AB_WHEEL, HAMMER_CURL, CRUNCH]).await;
    set_increment(&app.pool, DEADLIFT, 2.5).await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    app.load(AB_WHEEL, None, Some(app.vest), None).await;
    app.load_bands(HAMMER_CURL, &[(10.0, 1), (15.0, 1)]).await;

    // The 6 kg bar goes up 2 by 2 kg; nothing is lighter than it, so 5 % is just rounded
    assert_eq!(
        warmup_loads(&app, DEADLIFT, &[47, 46, 6, 5, 0]).await,
        [Some(46.0), Some(46.0), Some(6.0), Some(5.0), None]
    );
    // Ingots of 1.25 kg, up to 20 kg
    assert_eq!(
        warmup_loads(&app, AB_WHEEL, &[6, 40]).await,
        [Some(5.0), Some(20.0)]
    );
    assert_eq!(
        warmup_loads(&app, HAMMER_CURL, &[14, 24, 60]).await,
        [Some(10.0), Some(15.0), Some(25.0)]
    );
    // Without equipment, down to the increment. Without a 1RM, unloaded
    set_increment(&app.pool, CRUNCH, 2.5).await;
    assert_eq!(warmup_loads(&app, CRUNCH, &[49]).await, [Some(47.5)]);
    assert_eq!(warmup_loads(&app, SQUAT, &[50]).await, [None]);
}

#[tokio::test]
async fn warmups_follow_the_equipment_and_working_sets_do_not() {
    let app = App::new().await;
    lift_100_kg(&app, &[DEADLIFT]).await;
    set_increment(&app.pool, DEADLIFT, 1.0).await;
    let workout = app.program(&[&[(DEADLIFT, 0.0), (DEADLIFT, 0.0)]]).await;
    let mut stored = app
        .pool
        .run_in_connection(async move |conn| Ok(Workout::get_with_steps(conn, workout).await?))
        .await
        .unwrap()
        .unwrap();
    for (step, kind) in stored
        .steps
        .iter_mut()
        .zip([StepType::Warmup, StepType::Exercise])
    {
        step.kind = kind;
        step.weight = None;
        step.one_rm_pct = Some(47);
    }
    let steps = stored.steps.clone();
    workouts::save_workout(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        true,
        stored,
    )
    .await
    .unwrap();
    assert_eq!(step_weight(&app.pool, workout, 0).await, Some(47.0));

    app.load(DEADLIFT, Some(app.bar), None, None).await;
    assert_eq!(step_weight(&app.pool, workout, 0).await, Some(46.0));
    assert_eq!(step_weight(&app.pool, workout, 1).await, Some(47.0));

    // Resolved too for the steps being edited: just the working set can't be loaded
    let issues = workouts::get_loading_issues(&app.pool, Some(app.zone), steps)
        .await
        .unwrap();
    assert_eq!(issues.len(), 1);
    assert_eq!(
        (issues[0].weight, &issues[0].steps[..]),
        (Some(47.0), &[1][..])
    );
}
