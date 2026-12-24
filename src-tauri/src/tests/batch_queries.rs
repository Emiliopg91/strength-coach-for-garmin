use rusqlite_orm::{dao::Repository, database::DatabasePool, types::where_clause::Where};

use std::collections::HashSet;

use crate::{
    dao::{
        activities::step::ActivityStep,
        exercises::{self, Exercise, ExerciseRepository},
    },
    dto::activities::ActivityDetails,
    logic::activities::helpers::queries::{fetch_activities_details, fetch_activity_details},
    tests::common,
};

const BENCH: (u16, u16) = (0, 1);
const CABLE_ROW: (u16, u16) = (23, 20);
const PULL_UP: (u16, u16) = (21, 38);

async fn exercises(db: &DatabasePool, keys: &[(u16, u16)]) -> Vec<exercises::Exercise> {
    ExerciseRepository::select()
        .where_(Where::InMultiple(
            vec![
                exercises::entity::columns::CATEGORY,
                exercises::entity::columns::ID,
            ],
            keys.iter()
                .map(|(cat, id)| vec![(*cat).into(), (*id).into()])
                .collect(),
        ))
        .fetch(db)
        .await
        .unwrap()
}

/// Muscles of an exercise as sorted `(name, is_primary)` pairs, to compare regardless of order.
fn muscles(exercise: &exercises::Exercise) -> Vec<(String, bool)> {
    let mut muscles: Vec<_> = exercise
        .muscles
        .iter()
        .map(|m| (m.muscle.clone(), m.is_primary))
        .collect();
    muscles.sort();
    muscles
}

#[tokio::test]
async fn batched_muscles_match_the_relationship_fetcher() {
    let db = common::test_db().await;
    let mut batched = exercises(&db, &[BENCH, CABLE_ROW, PULL_UP]).await;
    let mut one_by_one = batched.clone();

    let (batched, one_by_one) = db
        .run_in_connection(async move |conn| {
            Exercise::fill_muscles(conn, &mut batched).await?;
            for exercise in &mut one_by_one {
                exercise.fetch_muscles_relationship_in(conn).await?;
            }
            Ok((batched, one_by_one))
        })
        .await
        .unwrap();

    assert!(batched.iter().any(|e| !e.muscles.is_empty()));
    for (batched, single) in batched.iter().zip(&one_by_one) {
        assert_eq!(muscles(batched), muscles(single));
    }
}

/// Details as JSON with their muscle lists sorted, as they come from a `HashSet` in any order.
fn normalized(details: &[ActivityDetails]) -> serde_json::Value {
    let mut value = serde_json::to_value(details).unwrap();
    for detail in value.as_array_mut().unwrap() {
        for key in ["primaryMuscles", "secondaryMuscles"] {
            detail[key]
                .as_array_mut()
                .unwrap()
                .sort_by_key(|m| m.as_str().unwrap().to_string());
        }
    }
    value
}

#[tokio::test]
async fn batched_activity_details_match_single_ones_in_the_given_order() {
    let db = common::test_db().await;
    db.run_in_transaction(async move |tx| {
        for (date, exercise) in [(1, BENCH), (2, CABLE_ROW)] {
            let mut activity = common::activity(date);
            activity.steps = vec![
                common::set(date, 0, exercise, 10, 50.0),
                common::set(date, 1, exercise, 8, 55.0),
            ];
            activity.laps = vec![common::lap(date, 0, None)];
            activity.data = Some(common::additional_data(date));
            common::insert_activity(tx, activity).await;
        }
        Ok(())
    })
    .await
    .unwrap();

    let (batched, single) = db
        .run_in_connection(async move |conn| {
            let batched = fetch_activities_details(conn, &[2, 1], true, true).await?;
            let single = vec![
                fetch_activity_details(conn, 2, true, true).await?,
                fetch_activity_details(conn, 1, true, true).await?,
            ];
            Ok((batched, single))
        })
        .await
        .unwrap();

    let batched = normalized(&batched);
    assert_eq!(batched, normalized(&single));
    assert_eq!(batched[0]["timestamp"], 2);
    // Each activity only gets the muscles of its own exercises
    assert_ne!(batched[0]["primaryMuscles"], batched[1]["primaryMuscles"]);
}

#[tokio::test]
async fn no_activities_give_no_details() {
    let db = common::test_db().await;

    let details = db
        .run_in_connection(async move |conn| {
            Ok(fetch_activities_details(conn, &[], true, true).await?)
        })
        .await
        .unwrap();

    assert!(details.is_empty());
}

/// Inserts an activity on `date` with one set per `(exercise, reps)`, all at 50 kg with a target
/// of 10 reps.
async fn log_sets(db: &DatabasePool, date: u32, hide_stats: bool, sets: &[((u16, u16), u16)]) {
    let sets = sets.to_vec();
    db.run_in_transaction(async move |tx| {
        let mut activity = common::activity(date);
        activity.hide_stats = hide_stats;
        activity.steps = sets
            .iter()
            .enumerate()
            .map(|(idx, &(exercise, reps))| {
                let mut set = common::set(date, idx as u8, exercise, reps, 50.0);
                set.reps_ref = Some(10);
                set
            })
            .collect();
        common::insert_activity(tx, activity).await;
        Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn latest_exercise_sets_take_the_last_n_activities_of_each_exercise() {
    let db = common::test_db().await;
    log_sets(&db, 1, false, &[(BENCH, 8), (CABLE_ROW, 8)]).await;
    log_sets(&db, 2, false, &[(BENCH, 9), (BENCH, 7)]).await;
    log_sets(&db, 3, false, &[(BENCH, 10)]).await;
    // Hidden from the stats, so it isn't among the latest
    log_sets(&db, 4, true, &[(BENCH, 12), (CABLE_ROW, 12)]).await;
    log_sets(&db, 5, false, &[(PULL_UP, 6)]).await;

    let keys: HashSet<(u16, u16)> = [BENCH, CABLE_ROW].into();
    let sets = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStep::get_latest_exercise_sets(conn, &keys, 2).await?)
        })
        .await
        .unwrap();

    let got: Vec<_> = sets
        .iter()
        .map(|s| {
            (
                s.activity,
                s.idx,
                (s.ex_cat.unwrap(), s.ex_id.unwrap()),
                s.reps,
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            (3, 0, BENCH, Some(10)),
            (2, 0, BENCH, Some(9)),
            (2, 1, BENCH, Some(7)),
            (1, 1, CABLE_ROW, Some(8)),
        ]
    );
    // Every field comes populated, not only the ones the progression reads
    assert!(
        sets.iter()
            .all(|s| s.reps_ref == Some(10) && s.weight.is_some())
    );
}

#[tokio::test]
async fn latest_exercise_sets_of_no_activities_are_empty() {
    let db = common::test_db().await;
    log_sets(&db, 1, false, &[(BENCH, 8)]).await;

    let sets = db
        .run_in_connection(async move |conn| {
            let none = ActivityStep::get_latest_exercise_sets(conn, &[BENCH].into(), 0).await?;
            let other = ActivityStep::get_latest_exercise_sets(conn, &[PULL_UP].into(), 3).await?;
            Ok((none.len(), other.len()))
        })
        .await
        .unwrap();
    assert_eq!(sets, (0, 0));
}
