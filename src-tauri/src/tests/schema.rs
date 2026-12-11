use rusqlite_orm::{
    dao::Repository, database::builder::DatabaseConnectionBuilder, ddls, rusqlite::params,
};

use crate::{
    dao::{
        activity::ActivityRepository,
        activity_data::{ActivityData, ActivityDataRepository},
        activity_step::ActivityStepRepository,
        workout::{Workout, WorkoutRepository},
    },
    schema_ddls,
    tests::common,
};

#[tokio::test]
async fn schema_version_matches_last_ddl() {
    let db = common::test_db().await;
    let last = ddls!("../resources/ddl")
        .iter()
        .map(|d| d.version)
        .max()
        .unwrap();

    let version: u16 = db
        .run_in_connection(async move |conn| {
            Ok(conn.pragma_query_value(None, "user_version", |r| r.get(0))?)
        })
        .await
        .unwrap();

    assert_eq!(version, last);
}

#[test]
fn schema_ddls_are_consecutive_from_the_initial_one_with_the_data_migration_hooks() {
    let ddls = schema_ddls();

    let versions: Vec<_> = ddls.iter().map(|d| d.version).collect();
    assert_eq!(versions, (1..=versions.len() as u16).collect::<Vec<_>>());
    let hooked: Vec<_> = ddls
        .iter()
        .filter(|d| d.update_fn.is_some())
        .map(|d| d.version)
        .collect();
    assert_eq!(hooked, [3]);
}

#[tokio::test]
async fn migration_3_keeps_the_first_valid_position_in_degrees() {
    const QUARTER_TURN: i32 = 1 << 30;
    const INVALID: i32 = i32::MAX;
    let track = |points: &[(i32, i32)]| -> Vec<u8> {
        points
            .iter()
            .flat_map(|(lat, lon)| [lat.to_be_bytes(), lon.to_be_bytes()].concat())
            .collect()
    };

    let db = DatabaseConnectionBuilder::default()
        .enable_foreign_keys()
        .build("migration_3")
        .expect("in-memory database");
    let v2: Vec<_> = schema_ddls()
        .into_iter()
        .filter(|d| d.version <= 2)
        .collect();
    db.create_schema(&v2).await.unwrap();

    // 1: fix after some records without it; 2: never a fix; 3: no track; 4: no additional data
    let tracks = [
        (
            1,
            Some(track(&[
                (INVALID, INVALID),
                (INVALID, 5),
                (QUARTER_TURN, -QUARTER_TURN),
                (0, 0),
            ])),
        ),
        (2, Some(track(&[(INVALID, INVALID), (7, INVALID)]))),
        (3, None),
    ];
    db.run_in_transaction(async move |tx| {
        for date in 1..=4 {
            common::insert_activity(tx, common::activity(date)).await;
        }
        for (activity, coordinates) in tracks {
            tx.execute(
                "INSERT INTO ACTIVITY_DATA (activity, coordinates) VALUES (?1, ?2)",
                params![activity, coordinates],
            )?;
        }
        Ok(())
    })
    .await
    .unwrap();

    db.create_schema(&schema_ddls()).await.unwrap();

    let mut stored = db
        .run_in_connection(async move |conn| {
            Ok(ActivityDataRepository::select().fetch_in(conn).await?)
        })
        .await
        .unwrap();
    stored.sort_by_key(|d| d.activity);

    let firsts: Vec<_> = stored
        .iter()
        .map(|d| (d.activity, d.get_first_coordinates()))
        .collect();
    assert_eq!(firsts, [(1, Some((90.0, -90.0))), (2, None), (3, None)]);
    assert_eq!(
        stored[0].first_coordinates,
        Some(ActivityData::build_first_coordinates_blob((90.0, -90.0)))
    );
    assert!(stored[1..].iter().all(|d| d.first_coordinates.is_none()));
}

#[tokio::test]
async fn every_exercise_has_muscles_but_the_generics_of_mixed_categories() {
    let db = common::test_db().await;

    let (muscles, without_primary) = db
        .run_in_connection(async move |conn| {
            let mut stmt = conn.prepare(
                "SELECT c.name || '/' || e.name FROM EXERCISE e
                 JOIN EXERCISE_CATEGORY c ON c.id = e.category
                 WHERE NOT EXISTS (
                     SELECT 1 FROM MUSCLE_EXERCISE m WHERE m.is_primary
                     AND m.exercise_category = e.category AND m.exercise_id = e.id
                 ) ORDER BY c.name, e.name",
            )?;
            let without_primary = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            let muscles: u32 = conn.query_row("SELECT COUNT(*) FROM MUSCLE", [], |r| r.get(0))?;
            Ok((muscles, without_primary))
        })
        .await
        .unwrap();

    assert_eq!(muscles, 17);
    assert_eq!(
        without_primary,
        [
            "BANDED_EXERCISES/",
            "CARDIO/",
            "SANDBAG/",
            "SUSPENSION/",
            "TOTAL_BODY/",
            "WARM_UP/"
        ]
    );
}

#[tokio::test]
async fn schema_creation_is_idempotent() {
    let db = common::test_db().await;
    db.create_schema(&ddls!("../resources/ddl")).await.unwrap();
}

#[tokio::test]
async fn activity_roundtrip_with_relationships() {
    let db = common::test_db().await;

    let mut activity = common::activity(1_700_000_000);
    activity.steps = vec![common::set(1_700_000_000, 0, (28, 0), 5, 100.0)];
    activity.data = Some(common::additional_data(1_700_000_000));
    activity.notes = Some("Felt strong".to_string());
    activity.distance = Some(1_000.0);

    let mut tx_activity = activity.clone();
    db.run_in_transaction(async move |tx| {
        let mut workout = Workout {
            id: 0,
            name: "Leg day".to_string(),
            enabled: true,
            notes: Some(String::new()),
            steps: Vec::new(),
            connect_id: None,
            connect_created_time: None,
            progression: true,
        };
        WorkoutRepository::insert()
            .item(&mut workout)
            .execute_in(tx)
            .await?;
        tx_activity.workout = Some(workout.id);
        common::insert_activity(tx, tx_activity).await;
        Ok(())
    })
    .await
    .unwrap();

    let stored = db
        .run_in_connection(async move |conn| {
            let mut s = ActivityRepository::select_by_id_in(conn, 1_700_000_000_u32)
                .await?
                .unwrap();
            s.fetch_steps_relationship_in(conn).await?;
            s.fetch_data_relationship_in(conn).await?;
            s.fetch_workout_obj_relationship_in(conn).await?;
            Ok(s)
        })
        .await
        .unwrap();

    assert_eq!(stored.name, activity.name);
    assert_eq!(stored.steps.len(), 1);
    assert_eq!(stored.steps[0].weight, Some(1000));
    assert!(stored.data.is_some());
    assert_eq!(stored.notes.as_deref(), Some("Felt strong"));
    assert_eq!(stored.distance, Some(1_000.0));
    let workout = stored.workout_obj.unwrap();
    assert!(workout.enabled);
    assert_eq!(workout.name, "Leg day");
}

#[tokio::test]
async fn deleting_an_activity_cascades() {
    let db = common::test_db().await;

    let mut activity = common::activity(1);
    activity.steps = vec![common::set(1, 0, (28, 0), 5, 100.0)];
    activity.data = Some(common::additional_data(1));

    db.run_in_transaction(async move |tx| {
        common::insert_activity(tx, activity.clone()).await;
        activity.delete_by_id_in(tx).await?;
        Ok(())
    })
    .await
    .unwrap();

    let (sets, data) = db
        .run_in_connection(async move |conn| {
            Ok((
                ActivityStepRepository::select().fetch_in(conn).await?.len(),
                ActivityDataRepository::select().fetch_in(conn).await?.len(),
            ))
        })
        .await
        .unwrap();

    assert_eq!((sets, data), (0, 0));
}

#[tokio::test]
async fn set_requires_known_exercise() {
    let db = common::test_db().await;

    let mut activity = common::activity(1);
    activity.steps = vec![common::set(1, 0, (9999, 9999), 5, 100.0)];

    let res = db
        .run_in_transaction(async move |tx| {
            let mut sets = std::mem::take(&mut activity.steps);
            ActivityRepository::insert()
                .item(&mut activity.clone())
                .execute_in(tx)
                .await?;
            ActivityStepRepository::insert()
                .item(&mut sets[0])
                .execute_in(tx)
                .await?;
            Ok(())
        })
        .await;

    assert!(res.is_err());
}

#[tokio::test]
async fn catalogs_in_use_cannot_be_deleted() {
    let db = common::test_db().await;
    db.run_in_transaction(async move |tx| {
        let mut activity = common::activity(1);
        activity.steps = vec![common::set(1, 0, (0, 1), 10, 50.0)];
        common::insert_activity(tx, activity).await;
        Ok(())
    })
    .await
    .unwrap();
    let run = async |sql: &str| {
        let sql = sql.to_string();
        db.run_in_transaction(async move |tx| {
            tx.execute_batch(&sql)?;
            Ok(())
        })
        .await
    };

    assert!(
        run("DELETE FROM SUB_SPORT WHERE sport = 10 AND id = 20")
            .await
            .is_err()
    );
    assert!(
        run("DELETE FROM EXERCISE WHERE category = 0 AND id = 1")
            .await
            .is_err()
    );
}
