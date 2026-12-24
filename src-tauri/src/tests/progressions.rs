use rusqlite_orm::{dao::Repository, database::DatabasePool, types::where_clause::Where};
use rustyfit::profile::typedef::Intensity;

use crate::utils::weight::from_kg;
use crate::{
    dao::{
        activity_step::ActivityStepRepository,
        exercise::{self, Exercise, ExerciseRepository},
        workout::{self, Workout, WorkoutRepository},
        workout_step::{StepType, WorkoutStep, WorkoutStepRepository},
    },
    dto::exercises::ProgressionSuggestion,
    logic::exercises::{
        self,
        helpers::progressions::{
            deload_drop, dismiss_progression, fetch_progression_suggestion, progression_suggestions,
        },
    },
    tests::common,
};

const BENCH: (u16, u16) = (0, 1);
const CABLE_ROW: (u16, u16) = (23, 20);
const PULL_UP: (u16, u16) = (21, 38);

async fn configure(db: &DatabasePool, exercise: (u16, u16), unilateral: bool, range: &str) {
    let range = range.to_string();
    db.run_in_transaction(async move |tx| {
        ExerciseRepository::update()
            .set(exercise::entity::columns::UNILATERAL, unilateral.into())
            .set(exercise::entity::columns::REPS, range.into())
            .where_(Where::And(vec![
                Where::Eq(exercise::entity::columns::CATEGORY, exercise.0.into()),
                Where::Eq(exercise::entity::columns::ID, exercise.1.into()),
            ]))
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();
}

async fn disable_progression(db: &DatabasePool, exercise: (u16, u16)) {
    db.run_in_transaction(async move |tx| {
        ExerciseRepository::update()
            .set(exercise::entity::columns::PROGRESSION, false.into())
            .where_(Where::And(vec![
                Where::Eq(exercise::entity::columns::CATEGORY, exercise.0.into()),
                Where::Eq(exercise::entity::columns::ID, exercise.1.into()),
            ]))
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();
}

/// Logs an activity on `date` with one set per `(reps, weight)` pair.
async fn log_activity(db: &DatabasePool, date: u32, exercise: (u16, u16), sets: &[(u16, f32)]) {
    let sets = sets.to_vec();
    db.run_in_transaction(async move |tx| {
        let mut activity = common::activity(date);
        activity.steps = sets
            .iter()
            .enumerate()
            .map(|(idx, &(reps, weight))| common::set(date, idx as u8, exercise, reps, weight))
            .collect();
        common::insert_activity(tx, activity).await;
        Ok(())
    })
    .await
    .unwrap();
}

/// Programs a workout with three sets of `exercise` at `weight` x `reps`.
async fn program(db: &DatabasePool, exercise: (u16, u16), weight: f32, reps: u16) {
    let name = format!("Plan {}-{}", exercise.0, exercise.1);
    db.run_in_transaction(async move |tx| {
        let mut workout = Workout {
            id: 0,
            name: name.clone(),
            enabled: true,
            notes: None,
            steps: Vec::new(),
            connect_id: None,
            connect_created_time: None,
            progression: true,
            auto_notes: true,
            deleted: false,
        };
        WorkoutRepository::insert()
            .item(&mut workout)
            .execute_in(tx)
            .await?;

        let mut steps: Vec<_> = (0..3)
            .map(|idx| {
                WorkoutStep::active(
                    workout.id,
                    idx,
                    Intensity::ACTIVE,
                    Some(exercise),
                    from_kg(weight),
                    Some(reps),
                    None,
                    None,
                )
            })
            .collect();
        let mut insert = WorkoutStepRepository::insert();
        for step in &mut steps {
            insert = insert.item(step);
        }
        insert.execute_in(tx).await?;
        Ok(())
    })
    .await
    .unwrap();
}

async fn suggestion(db: &DatabasePool, exercise: (u16, u16)) -> Option<ProgressionSuggestion> {
    db.run_in_connection(async move |conn| {
        Ok(fetch_progression_suggestion(conn, exercise.0, exercise.1).await?)
    })
    .await
    .unwrap()
}

async fn dismiss(db: &DatabasePool, exercise: (u16, u16)) {
    db.run_in_connection(async move |conn| {
        Ok(dismiss_progression(conn, exercise.0, exercise.1).await?)
    })
    .await
    .unwrap();
}

fn suggested(weight: f32, reps: u16) -> Option<ProgressionSuggestion> {
    Some(ProgressionSuggestion {
        weight: from_kg(weight),
        reps,
        stall: false,
    })
}

// Bilateral, weighted

#[tokio::test]
async fn bilateral_top_of_range_adds_weight_and_resets_reps() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0), (13, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(102.0, 8));
}

#[tokio::test]
async fn bilateral_middle_of_range_targets_max_reps() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(10, 100.0), (11, 100.0), (10, 100.0)]).await;
    program(&db, BENCH, 100.0, 10).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(100.0, 12));
}

#[tokio::test]
async fn bilateral_bottom_of_range_targets_middle_reps() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(8, 100.0), (9, 100.0), (8, 100.0)]).await;
    program(&db, BENCH, 100.0, 8).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(100.0, 10));
}

#[tokio::test]
async fn custom_range_drives_brackets() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "4-5-6").await;
    log_activity(&db, 1, BENCH, &[(6, 120.0), (6, 120.0)]).await;
    program(&db, BENCH, 120.0, 6).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(122.0, 4));
}

#[tokio::test]
async fn only_latest_activity_is_considered() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    log_activity(&db, 2, BENCH, &[(8, 100.0), (8, 100.0)]).await;
    program(&db, BENCH, 100.0, 8).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(100.0, 10));
}

#[tokio::test]
async fn sets_in_different_brackets_follow_the_weakest() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0), (9, 100.0)]).await;
    program(&db, BENCH, 100.0, 8).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(100.0, 10));
}

#[tokio::test]
async fn missed_programmed_target_does_not_lower_it() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0), (9, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn heavier_programmed_weight_is_not_lowered() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 104.0, 6).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn sets_below_range_give_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "10-12").await;
    log_activity(&db, 1, BENCH, &[(10, 84.0), (10, 84.0), (4, 84.0)]).await;
    program(&db, BENCH, 84.0, 10).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn sets_with_different_weights_give_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 60.0), (12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

// Unilateral, weighted: logged and programmed reps count both sides

#[tokio::test]
async fn unilateral_top_of_range_adds_weight_and_resets_reps() {
    let db = common::test_db().await;
    configure(&db, CABLE_ROW, true, "8-10-12").await;
    log_activity(&db, 1, CABLE_ROW, &[(24, 20.0), (24, 20.0)]).await;
    program(&db, CABLE_ROW, 20.0, 24).await;

    assert_eq!(suggestion(&db, CABLE_ROW).await, suggested(22.0, 16));
}

#[tokio::test]
async fn unilateral_middle_of_range_targets_max_reps() {
    let db = common::test_db().await;
    configure(&db, CABLE_ROW, true, "8-10-12").await;
    log_activity(&db, 1, CABLE_ROW, &[(20, 20.0), (22, 20.0)]).await;
    program(&db, CABLE_ROW, 20.0, 20).await;

    assert_eq!(suggestion(&db, CABLE_ROW).await, suggested(20.0, 24));
}

#[tokio::test]
async fn unilateral_bottom_of_range_targets_middle_reps() {
    let db = common::test_db().await;
    configure(&db, CABLE_ROW, true, "8-10-12").await;
    log_activity(&db, 1, CABLE_ROW, &[(16, 20.0), (18, 20.0)]).await;
    program(&db, CABLE_ROW, 20.0, 16).await;

    assert_eq!(suggestion(&db, CABLE_ROW).await, suggested(20.0, 20));
}

#[tokio::test]
async fn unilateral_reps_are_halved_before_bracketing() {
    let db = common::test_db().await;
    configure(&db, CABLE_ROW, true, "8-10-12").await;
    // 23 total reps is 11 per side: still the middle bracket, not the top one
    log_activity(&db, 1, CABLE_ROW, &[(23, 20.0), (23, 20.0)]).await;
    program(&db, CABLE_ROW, 20.0, 20).await;

    assert_eq!(suggestion(&db, CABLE_ROW).await, suggested(20.0, 24));
}

// Bodyweight (no load)

#[tokio::test]
async fn bodyweight_middle_of_range_targets_max_reps_without_weight() {
    let db = common::test_db().await;
    configure(&db, PULL_UP, false, "8-10-12").await;
    log_activity(&db, 1, PULL_UP, &[(10, 0.0), (10, 0.0)]).await;
    program(&db, PULL_UP, 0.0, 10).await;

    assert_eq!(suggestion(&db, PULL_UP).await, suggested(0.0, 12));
}

#[tokio::test]
async fn bodyweight_bottom_of_range_targets_middle_reps_without_weight() {
    let db = common::test_db().await;
    configure(&db, PULL_UP, false, "8-10-12").await;
    log_activity(&db, 1, PULL_UP, &[(8, 0.0), (9, 0.0)]).await;
    program(&db, PULL_UP, 0.0, 8).await;

    assert_eq!(suggestion(&db, PULL_UP).await, suggested(0.0, 10));
}

#[tokio::test]
async fn bodyweight_top_of_range_adds_weight() {
    let db = common::test_db().await;
    configure(&db, PULL_UP, false, "8-10-12").await;
    log_activity(&db, 1, PULL_UP, &[(12, 0.0), (12, 0.0)]).await;
    program(&db, PULL_UP, 0.0, 12).await;

    assert_eq!(suggestion(&db, PULL_UP).await, suggested(2.0, 8));
}

#[tokio::test]
async fn unilateral_bodyweight_top_of_range_adds_weight() {
    let db = common::test_db().await;
    configure(&db, PULL_UP, true, "8-10-12").await;
    log_activity(&db, 1, PULL_UP, &[(24, 0.0), (24, 0.0)]).await;
    program(&db, PULL_UP, 0.0, 24).await;

    assert_eq!(suggestion(&db, PULL_UP).await, suggested(2.0, 16));
}

// Missing data / nothing to change

#[tokio::test]
async fn no_logged_sets_give_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 8).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn no_programmed_steps_give_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn steps_already_at_suggestion_give_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 102.0, 8).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn steps_of_disabled_workouts_give_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (11, 100.0)]).await;
    program(&db, BENCH, 100.0, 10).await;
    db.run_in_transaction(async move |tx| {
        WorkoutRepository::update()
            .set(workout::entity::columns::ENABLED, false.into())
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn status_ignores_disabled_workouts() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 110.0, 12).await;
    db.run_in_transaction(async move |tx| {
        WorkoutRepository::update()
            .set(workout::entity::columns::ENABLED, false.into())
            // Names are unique, and `program` gives every workout of an exercise the same one
            .set(workout::entity::columns::NAME, "Disabled".into())
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();
    let status = async || {
        exercises::get_progression_status(&db, BENCH.0, BENCH.1)
            .await
            .unwrap()
    };

    assert_eq!(status().await, None);

    program(&db, BENCH, 100.0, 8).await;
    assert_eq!(status().await, suggested(100.0, 8));
}

#[tokio::test]
async fn steps_of_workouts_without_progression_give_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (11, 100.0)]).await;
    program(&db, BENCH, 100.0, 10).await;
    db.run_in_transaction(async move |tx| {
        WorkoutRepository::update()
            .set(workout::entity::columns::PROGRESSION, false.into())
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();

    assert_eq!(suggestion(&db, BENCH).await, None);
    let suggested = db
        .run_in_connection(async move |conn| Ok(progression_suggestions(conn).await?))
        .await
        .unwrap();
    assert!(suggested.is_empty());
}

#[tokio::test]
async fn disabled_progression_gives_no_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    disable_progression(&db, BENCH).await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

// Warm-ups and the like don't count

#[tokio::test]
async fn light_warmup_set_in_activity_does_not_block_the_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    db.run_in_transaction(async move |tx| {
        let mut warmup = common::set(1, 2, BENCH, 15, 40.0);
        warmup.kind = StepType::Warmup;
        ActivityStepRepository::insert()
            .item(&mut warmup)
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();
    program(&db, BENCH, 100.0, 12).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(102.0, 8));
}

#[tokio::test]
async fn programmed_warmup_alone_does_not_trigger_the_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(10, 100.0), (10, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;
    db.run_in_transaction(async move |tx| {
        let plan = common::workout_id(tx, "Plan 0-1").await;
        WorkoutStepRepository::insert()
            .item(&mut WorkoutStep::active(
                plan,
                3,
                Intensity::WARMUP,
                Some(BENCH),
                400,
                Some(15),
                None,
                None,
            ))
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn progression_suggestions_lists_only_exercises_with_a_suggestion() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;
    // Logged but never programmed: nothing to raise
    configure(&db, CABLE_ROW, false, "8-10-12").await;
    log_activity(&db, 2, CABLE_ROW, &[(12, 50.0), (12, 50.0)]).await;

    let suggested = db
        .run_in_connection(async move |conn| Ok(progression_suggestions(conn).await?))
        .await
        .unwrap();

    assert_eq!(
        suggested
            .into_keys()
            .collect::<std::collections::HashSet<_>>(),
        std::collections::HashSet::from([BENCH])
    );
    assert!(suggestion(&db, CABLE_ROW).await.is_none());
}

// Dismissed suggestions

#[tokio::test]
async fn dismissed_suggestion_is_hidden() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;

    dismiss(&db, BENCH).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
    let suggested = db
        .run_in_connection(async move |conn| Ok(progression_suggestions(conn).await?))
        .await
        .unwrap();
    assert!(suggested.is_empty());
}

#[tokio::test]
async fn new_qualifying_activity_shows_dismissed_suggestion_again() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;
    dismiss(&db, BENCH).await;

    log_activity(&db, 2, BENCH, &[(12, 100.0), (12, 100.0)]).await;

    assert_eq!(suggestion(&db, BENCH).await, suggested(102.0, 8));
}

#[tokio::test]
async fn non_qualifying_activity_after_dismissal_suggests_nothing_until_one_qualifies() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;
    dismiss(&db, BENCH).await;

    log_activity(&db, 2, BENCH, &[(12, 100.0), (7, 100.0)]).await;
    assert_eq!(suggestion(&db, BENCH).await, None);

    log_activity(&db, 3, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    assert_eq!(suggestion(&db, BENCH).await, suggested(102.0, 8));
}

#[tokio::test]
async fn changing_progression_parameters_clears_dismissal() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    log_activity(&db, 1, BENCH, &[(12, 100.0), (12, 100.0)]).await;
    program(&db, BENCH, 100.0, 12).await;
    dismiss(&db, BENCH).await;

    db.run_in_connection(async move |conn| {
        Ok(
            Exercise::set_progression_parameters(conn, BENCH.0, BENCH.1, "8-10-12".into(), 25)
                .await?,
        )
    })
    .await
    .unwrap();

    assert_eq!(suggestion(&db, BENCH).await, suggested(102.5, 8));
}

// Applying a deload

/// Applies `weight` x `reps` to the steps of `exercise`, as a deload or a raise.
async fn apply(db: &DatabasePool, exercise: (u16, u16), weight: f32, reps: u16, deload: bool) {
    db.run_in_transaction(async move |tx| {
        Ok(WorkoutStep::apply_progression(
            tx,
            exercise.0,
            exercise.1,
            from_kg(weight),
            reps,
            deload,
        )
        .await?)
    })
    .await
    .unwrap();
}

/// Loads programmed for `exercise`, as `(weight in tenths of a kg, reps)`.
async fn programmed_loads(db: &DatabasePool, exercise: (u16, u16)) -> Vec<(u16, u16)> {
    db.run_in_connection(async move |conn| {
        Ok(WorkoutStep::get_programmed_loads(conn, &[exercise].into()).await?)
    })
    .await
    .unwrap()
    .into_iter()
    .map(|(_, weight, reps)| (weight, reps))
    .collect()
}

#[tokio::test]
async fn deload_lowers_heavier_steps() {
    let db = common::test_db().await;
    program(&db, BENCH, 100.0, 12).await;

    apply(&db, BENCH, 97.5, 8, true).await;

    assert_eq!(programmed_loads(&db, BENCH).await, vec![(975, 8); 3]);
}

#[tokio::test]
async fn deload_lowers_reps_at_the_same_weight() {
    let db = common::test_db().await;
    program(&db, BENCH, 97.5, 12).await;

    apply(&db, BENCH, 97.5, 8, true).await;

    assert_eq!(programmed_loads(&db, BENCH).await, vec![(975, 8); 3]);
}

#[tokio::test]
async fn deload_never_raises_lighter_steps() {
    let db = common::test_db().await;
    program(&db, BENCH, 95.0, 12).await;

    apply(&db, BENCH, 97.5, 8, true).await;

    assert_eq!(programmed_loads(&db, BENCH).await, vec![(950, 12); 3]);
}

#[tokio::test]
async fn raise_never_lowers_heavier_steps() {
    let db = common::test_db().await;
    program(&db, BENCH, 100.0, 12).await;

    apply(&db, BENCH, 97.5, 8, false).await;

    assert_eq!(programmed_loads(&db, BENCH).await, vec![(1000, 12); 3]);
}

// Deload after a stall

/// Logs an activity on `date` with one set of `exercise` per `(reps, weight)` pair, all with a
/// target of `reps_ref`.
async fn log_targeted(
    db: &DatabasePool,
    date: u32,
    exercise: (u16, u16),
    sets: &[(u16, f32)],
    reps_ref: u16,
) {
    let sets = sets.to_vec();
    db.run_in_transaction(async move |tx| {
        let mut activity = common::activity(date);
        activity.steps = sets
            .iter()
            .enumerate()
            .map(|(idx, &(reps, weight))| {
                let mut set = common::set(date, idx as u8, exercise, reps, weight);
                set.reps_ref = Some(reps_ref);
                set
            })
            .collect();
        common::insert_activity(tx, activity).await;
        Ok(())
    })
    .await
    .unwrap();
}

const DAY: u32 = 24 * 60 * 60;

/// Logs one targeted activity per item of `last_set_reps`, `every` seconds apart: two sets
/// reaching the 12 reps target, then the last one with those reps, all at 100 kg.
async fn log_sessions_every(db: &DatabasePool, every: u32, last_set_reps: &[u16]) {
    for (n, &last) in (1..).zip(last_set_reps) {
        let sets = [(12, 100.0), (12, 100.0), (last, 100.0)];
        log_targeted(db, n * every, BENCH, &sets, 12).await;
    }
}

/// Logs the sessions of `log_sessions_every` a week apart.
async fn log_sessions(db: &DatabasePool, last_set_reps: &[u16]) {
    log_sessions_every(db, 7 * DAY, last_set_reps).await;
}

fn deload(weight: f32, reps: u16) -> Option<ProgressionSuggestion> {
    Some(ProgressionSuggestion {
        weight: from_kg(weight),
        reps,
        stall: true,
    })
}

#[tokio::test]
async fn missing_the_target_without_progress_suggests_a_deload() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 12).await;
    log_sessions(&db, &[11, 10, 9, 10]).await;

    assert_eq!(suggestion(&db, BENCH).await, deload(90.0, 8));
}

#[tokio::test]
async fn missing_the_target_by_less_each_time_is_no_stall() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 12).await;
    log_sessions(&db, &[8, 9, 10]).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn reaching_the_target_once_is_no_stall() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 12).await;
    log_sessions(&db, &[10, 12, 10, 10]).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn fewer_sessions_than_the_window_are_no_stall() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 12).await;
    log_sessions(&db, &[10, 10]).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn misses_closer_than_the_minimum_span_are_no_stall() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 12).await;
    // Three sessions within a week
    log_sessions_every(&db, 2 * DAY, &[10, 10, 10]).await;

    assert_eq!(suggestion(&db, BENCH).await, None);
}

#[tokio::test]
async fn frequent_misses_spanning_the_minimum_suggest_a_deload() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 12).await;
    // Every other day for two weeks
    log_sessions_every(&db, 2 * DAY, &[10, 10, 10, 10, 10, 10, 10, 10]).await;

    assert_eq!(suggestion(&db, BENCH).await, deload(90.0, 8));
}

#[tokio::test]
async fn sessions_before_the_window_do_not_count() {
    let db = common::test_db().await;
    configure(&db, BENCH, false, "8-10-12").await;
    program(&db, BENCH, 100.0, 12).await;
    // The target was reached before the last three weekly sessions
    log_sessions(&db, &[12, 10, 10, 10]).await;

    assert_eq!(suggestion(&db, BENCH).await, deload(90.0, 8));
}

#[test]
fn deload_drop_takes_a_tenth_in_whole_increments() {
    // 100 kg by 2 kg: 10 kg
    assert_eq!(deload_drop(1000, 20), 100);
    // 86 kg by 2 kg: 8.6 kg rounds to 8 kg
    assert_eq!(deload_drop(860, 20), 80);
    // 95 kg by 2.5 kg: 9.5 kg rounds to 10 kg
    assert_eq!(deload_drop(950, 25), 100);
}

#[test]
fn deload_drop_is_at_least_one_increment() {
    // 10 kg by 2.5 kg: 1 kg is less than half an increment
    assert_eq!(deload_drop(100, 25), 25);
}

#[test]
fn deload_drop_without_increment_is_the_plain_tenth() {
    assert_eq!(deload_drop(860, 0), 86);
}
