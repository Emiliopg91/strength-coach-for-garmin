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
