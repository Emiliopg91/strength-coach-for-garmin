use std::collections::HashSet;

use rusqlite_orm::{dao::Repository, database::DatabasePool};

use crate::{
    dao::{
        activities::{
            Activity,
            step::{ActivityStep, ActivityStepRepository, PercentageTotals},
        },
        exercises::Exercise,
        workouts::step::{ONE_RM_WINDOW_WEEKS, StepType},
    },
    tests::common,
};

const SQUAT: (u16, u16) = (28, 0);
const BENCH: (u16, u16) = (0, 0);
const WINDOW: u32 = ONE_RM_WINDOW_WEEKS * 7 * 24 * 3600;

async fn insert(db: &DatabasePool, activities: Vec<(u32, Vec<ActivityStep>)>) {
    db.run_in_transaction(async move |tx| {
        for (date, sets) in &activities {
            let mut activity = common::activity(*date);
            activity.steps = sets.clone();
            common::insert_activity(tx, activity).await;
        }
        Ok(())
    })
    .await
    .unwrap();
    update(db).await;
}

async fn update(db: &DatabasePool) {
    db.run_in_transaction(async move |tx| {
        ActivityStep::update_percentages(tx, &HashSet::from([SQUAT, BENCH])).await?;
        Ok(())
    })
    .await
    .unwrap();
}

/// Activity, index and intensity of every set, in order.
async fn intensities(db: &DatabasePool) -> Vec<(u32, u8, Option<u16>)> {
    sets(db, |s| s.intensity).await
}

/// Activity, index and performance of every set, in order.
async fn performances(db: &DatabasePool) -> Vec<(u32, u8, Option<u16>)> {
    sets(db, |s| s.performance).await
}

async fn sets(
    db: &DatabasePool,
    percentage: impl Fn(&ActivityStep) -> Option<u16>,
) -> Vec<(u32, u8, Option<u16>)> {
    let mut sets: Vec<_> = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStepRepository::select().fetch_in(conn).await?)
        })
        .await
        .unwrap()
        .into_iter()
        .map(|s: ActivityStep| (s.activity, s.idx, percentage(&s)))
        .collect();
    sets.sort_unstable();
    sets
}

#[tokio::test]
async fn relative_to_the_best_one_rm_up_to_the_activity_included() {
    let db = common::test_db().await;
    insert(
        &db,
        vec![
            (
                1,
                vec![
                    common::set(1, 0, SQUAT, 1, 100.0),
                    common::set(1, 1, SQUAT, 1, 90.0),
                ],
            ),
            (
                2,
                vec![
                    common::set(2, 0, SQUAT, 1, 110.0),
                    common::set(2, 1, SQUAT, 5, 80.0),
                    common::set(2, 2, BENCH, 5, 80.0),
                ],
            ),
            (3, vec![common::set(3, 0, SQUAT, 5, 88.0)]),
        ],
    )
    .await;

    assert_eq!(
        intensities(&db).await,
        [
            (1, 0, Some(100)),
            (1, 1, Some(90)),
            (2, 0, Some(100)),
            // Of the 110 kg of its own activity
            (2, 1, Some(73)),
            // First time: of the 90 kg its own 5 reps estimate
            (2, 2, Some(89)),
            (3, 0, Some(80)),
        ]
    );
}

#[tokio::test]
async fn only_the_previous_weeks_count() {
    let db = common::test_db().await;
    let (second, third) = (1 + WINDOW, 2 + 2 * WINDOW);
    insert(
        &db,
        vec![
            (1, vec![common::set(1, 0, SQUAT, 1, 100.0)]),
            (second, vec![common::set(second, 0, SQUAT, 1, 50.0)]),
            (third, vec![common::set(third, 0, SQUAT, 1, 50.0)]),
        ],
    )
    .await;

    assert_eq!(
        intensities(&db).await,
        [
            (1, 0, Some(100)),
            (second, 0, Some(50)),
            (third, 0, Some(100))
        ]
    );
}

#[tokio::test]
async fn sets_without_weight_or_not_of_exercise_have_none() {
    let db = common::test_db().await;
    let mut warmup = common::set(2, 1, SQUAT, 5, 50.0);
    warmup.kind = StepType::Warmup;
    insert(
        &db,
        vec![
            (1, vec![common::set(1, 0, SQUAT, 1, 100.0)]),
            (2, vec![common::set(2, 0, SQUAT, 5, 0.0), warmup]),
        ],
    )
    .await;

    assert_eq!(
        intensities(&db).await,
        [(1, 0, Some(100)), (2, 0, None), (2, 1, None)]
    );
}

#[tokio::test]
async fn activities_hidden_from_the_stats_neither_have_nor_give_one() {
    let db = common::test_db().await;
    insert(
        &db,
        vec![
            (1, vec![common::set(1, 0, SQUAT, 1, 100.0)]),
            (2, vec![common::set(2, 0, SQUAT, 1, 200.0)]),
            (3, vec![common::set(3, 0, SQUAT, 1, 50.0)]),
        ],
    )
    .await;
    assert_eq!(intensities(&db).await[2], (3, 0, Some(25)));

    db.run_in_transaction(async move |tx| {
        Activity::set_hide_stats(tx, 2, true).await?;
        Ok(())
    })
    .await
    .unwrap();
    update(&db).await;

    assert_eq!(
        intensities(&db).await,
        [(1, 0, Some(100)), (2, 0, None), (3, 0, Some(50))]
    );
}

#[tokio::test]
async fn unilateral_exercises_count_half_the_reps() {
    let db = common::test_db().await;
    insert(
        &db,
        vec![
            (1, vec![common::set(1, 0, SQUAT, 2, 100.0)]),
            (2, vec![common::set(2, 0, SQUAT, 2, 100.0)]),
        ],
    )
    .await;
    // Two reps estimate a 1RM of 102 kg
    assert_eq!(intensities(&db).await[1], (2, 0, Some(98)));

    db.run_in_transaction(async move |tx| {
        Exercise::set_unilateral(tx, SQUAT.0, SQUAT.1, true).await?;
        Ok(())
    })
    .await
    .unwrap();
    update(&db).await;

    assert_eq!(intensities(&db).await[1], (2, 0, Some(100)));
}

#[tokio::test]
async fn set_left_without_exercise_loses_it() {
    let db = common::test_db().await;
    insert(
        &db,
        vec![
            (1, vec![common::set(1, 0, SQUAT, 1, 100.0)]),
            (2, vec![common::set(2, 0, SQUAT, 1, 80.0)]),
        ],
    )
    .await;

    db.run_in_transaction(async move |tx| {
        ActivityStep::update_set(tx, 2, 0, (None, None), (Some(1), None), (Some(800), None))
            .await?;
        Ok(())
    })
    .await
    .unwrap();
    update(&db).await;

    assert_eq!(intensities(&db).await, [(1, 0, Some(100)), (2, 0, None)]);
    assert_eq!(performances(&db).await, [(1, 0, Some(100)), (2, 0, None)]);
}

#[tokio::test]
async fn totals_are_summed_by_activity_within_the_dates() {
    let db = common::test_db().await;
    insert(
        &db,
        vec![
            (1, vec![common::set(1, 0, SQUAT, 1, 0.0)]),
            (
                2,
                vec![
                    common::set(2, 0, SQUAT, 1, 100.0),
                    common::set(2, 1, SQUAT, 1, 50.0),
                    common::set(2, 2, BENCH, 1, 70.0),
                ],
            ),
            (3, vec![common::set(3, 0, SQUAT, 1, 60.0)]),
        ],
    )
    .await;

    let totals = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStep::get_percentage_totals(conn, None, Some(2)).await?)
        })
        .await
        .unwrap();
    assert_eq!(
        totals.into_iter().collect::<Vec<_>>(),
        [(
            2,
            PercentageTotals {
                intensity_sum: 250,
                intensity_sets: 3,
                // Only the best set of each exercise
                performance_sum: 200,
                performance_exercises: 2,
            }
        )]
    );
}

#[tokio::test]
async fn performance_compares_weight_and_reps_with_the_best_set() {
    let db = common::test_db().await;
    insert(
        &db,
        vec![
            (1, vec![common::set(1, 0, SQUAT, 10, 70.0)]),
            (
                2,
                vec![
                    common::set(2, 0, SQUAT, 10, 70.0),
                    common::set(2, 1, SQUAT, 8, 70.0),
                    common::set(2, 2, SQUAT, 10, 60.0),
                    common::set(2, 3, SQUAT, 0, 70.0),
                ],
            ),
        ],
    )
    .await;

    // 70 kg x 10 estimates a 1RM of 93 kg
    assert_eq!(
        performances(&db).await,
        [
            (1, 0, Some(100)),
            (2, 0, Some(100)),
            (2, 1, Some(92)),
            (2, 2, Some(86)),
            (2, 3, None),
        ]
    );
    assert_eq!(intensities(&db).await[4], (2, 3, Some(75)));
}
