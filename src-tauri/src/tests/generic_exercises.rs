use rusqlite_orm::dao::Repository;

use crate::{
    dao::{
        exercise::{ExerciseRepository, GENERIC_EXERCISE_ID},
        exercise_category::ExerciseCategoryRepository,
    },
    logic::exercises::helpers::queries::exercises_catalog,
    tests::common,
};

#[tokio::test]
async fn every_category_has_a_generic_exercise() {
    let db = common::test_db().await;
    let categories = ExerciseCategoryRepository::select()
        .fetch(&db)
        .await
        .unwrap();

    for category in categories {
        assert!(
            ExerciseRepository::select_by_id(&db, category.id, GENERIC_EXERCISE_ID)
                .await
                .unwrap()
                .is_some(),
            "{}",
            category.name
        );
    }
}

#[tokio::test]
async fn catalog_skips_generics_with_a_real_exercise_of_the_same_name() {
    let db = common::test_db().await;
    let catalog = db
        .run_in_connection(async move |conn| Ok(exercises_catalog(conn).await?))
        .await
        .unwrap();

    // Squats have a real SQUAT exercise; hyperextensions only the generic one
    assert!(!catalog[&28].iter().any(|e| e.id == GENERIC_EXERCISE_ID));
    assert!(catalog[&13].iter().any(|e| e.id == GENERIC_EXERCISE_ID));
}

#[tokio::test]
async fn catalog_comes_with_the_muscles_of_each_exercise() {
    let db = common::test_db().await;
    let catalog = db
        .run_in_connection(async move |conn| Ok(exercises_catalog(conn).await?))
        .await
        .unwrap();

    let squats = &catalog[&28];
    assert!(squats.iter().any(|e| !e.primary_muscles.is_empty()));
    for e in squats {
        assert!(
            e.secondary_muscles
                .iter()
                .all(|m| !e.primary_muscles.contains(m))
        );
    }
}

#[tokio::test]
async fn catalog_comes_with_the_average_time_per_rep_of_the_performed_exercises() {
    const BENCH: (u16, u16) = (0, 1);
    let db = common::test_db().await;
    db.run_in_transaction(async move |tx| {
        let timed = |activity, idx, reps, duration| {
            let mut set = common::set(activity, idx, BENCH, reps, 60.0);
            set.duration = duration;
            set
        };
        let mut activity = common::activity(1_000);
        activity.steps = vec![
            timed(1_000, 0, 10, Some(30)),
            timed(1_000, 1, 5, Some(55)),
            // Without time or reps there is nothing to measure
            timed(1_000, 2, 10, None),
            timed(1_000, 3, 0, Some(500)),
        ];
        common::insert_activity(tx, activity).await;

        let mut hidden = common::activity(2_000);
        hidden.hide_stats = true;
        hidden.steps = vec![timed(2_000, 0, 1, Some(100))];
        common::insert_activity(tx, hidden).await;
        Ok(())
    })
    .await
    .unwrap();

    let catalog = db
        .run_in_connection(async move |conn| Ok(exercises_catalog(conn).await?))
        .await
        .unwrap();
    let rep_time = |id| {
        catalog[&BENCH.0]
            .iter()
            .find(|e| e.id == id)
            .unwrap()
            .rep_time
    };
    // 85 seconds in 15 reps, rounded
    assert_eq!(rep_time(BENCH.1), Some(6));
    assert_eq!(rep_time(6), None);
}
