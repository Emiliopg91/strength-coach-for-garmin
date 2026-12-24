use rusqlite_orm::{dao::Repository, ddls};

use crate::{
    dao::{
        activities::{
            ActivityRepository,
            data::ActivityDataRepository,
            lap::ActivityLapRepository,
            step::{ActivityStep, ActivityStepRepository},
        },
        body::composition::BodyComposition,
        user::{DistanceUnit, Gender, User, WeightGoal, WeightUnit},
        workouts::{Workout, WorkoutRepository},
    },
    dto::{app::Settings, user::UserData},
    schema_ddls,
    tests::common,
    utils::translations::Languages,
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
fn schema_ddls_are_consecutive_from_the_initial_one() {
    let ddls = schema_ddls();

    let versions: Vec<_> = ddls.iter().map(|d| d.version).collect();
    assert_eq!(versions, (1..=versions.len() as u16).collect::<Vec<_>>());

    let with_hook: Vec<_> = ddls
        .iter()
        .filter(|d| d.update_fn.is_some())
        .map(|d| d.version)
        .collect();
    assert_eq!(with_hook, [10]);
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
    activity.laps = vec![common::lap(1_700_000_000, 0, Some((1, 2)))];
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
            auto_notes: true,
            deleted: false,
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
            s.fetch_laps_relationship_in(conn).await?;
            s.fetch_data_relationship_in(conn).await?;
            s.fetch_workout_obj_relationship_in(conn).await?;
            Ok(s)
        })
        .await
        .unwrap();

    assert_eq!(stored.name, activity.name);
    assert_eq!(stored.steps.len(), 1);
    assert_eq!(stored.steps[0].weight, Some(1000));
    assert_eq!(stored.laps.len(), 1);
    assert_eq!(stored.laps[0].start_latitude, Some(1));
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
    activity.laps = vec![common::lap(1, 0, None)];
    activity.data = Some(common::additional_data(1));

    db.run_in_transaction(async move |tx| {
        common::insert_activity(tx, activity.clone()).await;
        activity.delete_by_id_in(tx).await?;
        Ok(())
    })
    .await
    .unwrap();

    let (sets, laps, data) = db
        .run_in_connection(async move |conn| {
            Ok((
                ActivityStepRepository::select().fetch_in(conn).await?.len(),
                ActivityLapRepository::select().fetch_in(conn).await?.len(),
                ActivityDataRepository::select().fetch_in(conn).await?.len(),
            ))
        })
        .await
        .unwrap();

    assert_eq!((sets, laps, data), (0, 0, 0));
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

#[tokio::test]
async fn the_settings_move_to_the_table_of_the_user() {
    let db = rusqlite_orm::database::builder::DatabaseConnectionBuilder::default()
        .enable_foreign_keys()
        .build("user_migration")
        .unwrap();
    let ddls = schema_ddls();
    db.create_schema(&ddls[..7]).await.unwrap();
    db.run_in_connection(async move |conn| {
        conn.execute_batch(
            "INSERT OR REPLACE INTO SETTINGS (name, value) VALUES
                 ('gender', 'Female'), ('birth_date', ''), ('height', '175'),
                 ('weight_unit', 'Pounds'), ('start_boot', 'true'),
                 ('sync_on_start', 'true'), ('language', 'es');",
        )?;
        Ok(())
    })
    .await
    .unwrap();

    db.create_schema(&ddls).await.unwrap();

    assert_eq!(
        User::get(&db).await,
        UserData {
            daily_activity: Default::default(),
            weight_goal: Default::default(),
            gender: Some(Gender::Female),
            birth_date: None,
            height: Some(175),
        }
    );
    let left: u32 = db
        .run_in_connection(async move |conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'SETTINGS'",
                [],
                |r| r.get(0),
            )?)
        })
        .await
        .unwrap();
    assert_eq!(left, 0);
    let settings = Settings::load(&db).await;
    assert!(matches!(settings.weight_unit, WeightUnit::Pounds));
    assert!(matches!(settings.distance_unit, DistanceUnit::Kilometers));
    assert!(matches!(settings.language, Languages::Spanish));
    assert!(settings.sync_on_start);
}

#[tokio::test]
async fn the_target_weight_becomes_a_weight_goal() {
    let goal_of = async |name: &str, target: &str, weight: Option<u32>| {
        let db = rusqlite_orm::database::builder::DatabaseConnectionBuilder::default()
            .enable_foreign_keys()
            .build(name)
            .unwrap();
        let ddls = schema_ddls();
        db.create_schema(&ddls[..10]).await.unwrap();
        let target = target.to_string();
        db.run_in_connection(async move |conn| {
            conn.execute(
                "INSERT INTO USER (name, value) VALUES ('TargetWeight', ?1)",
                [target],
            )?;
            if let Some(weight) = weight {
                conn.execute(
                    "INSERT INTO BODY_METRIC (date, weight, fat_ratio, water_ratio)
                         VALUES (1, 900, 0, 0), (2, ?1, 0, 0)",
                    [weight],
                )?;
            }
            Ok(())
        })
        .await
        .unwrap();
        db.create_schema(&ddls).await.unwrap();
        User::get(&db).await.weight_goal
    };

    assert_eq!(
        goal_of("goal_cut", "77", Some(800)).await,
        WeightGoal::LoseHalf
    );
    assert_eq!(
        goal_of("goal_bulk", "85", Some(800)).await,
        WeightGoal::GainQuarter
    );
    assert_eq!(
        goal_of("goal_keep", "80.3", Some(800)).await,
        WeightGoal::Maintain
    );
    assert_eq!(
        goal_of("goal_unmeasured", "77", None).await,
        WeightGoal::Maintain
    );
}

#[tokio::test]
async fn past_records_are_computed_when_migrating() {
    let db = rusqlite_orm::database::builder::DatabaseConnectionBuilder::default()
        .enable_foreign_keys()
        .build("was_pr_migration")
        .unwrap();
    let ddls = schema_ddls();
    db.create_schema(&ddls[..9]).await.unwrap();
    db.run_in_connection(async move |conn| {
        conn.execute_batch(
            "INSERT INTO ACTIVITY (date, name, sport, sub_sport, total_elapsed_time) VALUES
                 (3, 'Third', 10, 20, 60), (1, 'First', 10, 20, 60), (2, 'Second', 10, 20, 60);
             INSERT INTO ACTIVITY_STEP
                 (activity, idx, kind, exercise_category, exercise_id, reps, weight, pr) VALUES
                 (3, 0, 'Exercise', 28, 0, 5, 1100, true),
                 (1, 0, 'Exercise', 28, 0, 5, 1000, false),
                 (2, 0, 'Exercise', 28, 0, 5, 900, false);",
        )?;
        Ok(())
    })
    .await
    .unwrap();

    db.create_schema(&ddls).await.unwrap();

    let steps: Vec<ActivityStep> = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStepRepository::select().fetch_in(conn).await?)
        })
        .await
        .unwrap();
    let mut flags: Vec<_> = steps
        .into_iter()
        .map(|s| (s.activity, s.was_pr, s.pr))
        .collect();
    flags.sort_unstable();
    assert_eq!(
        flags,
        [(1, true, false), (2, false, false), (3, true, true)]
    );
}

#[tokio::test]
async fn percentages_are_computed_when_migrating() {
    let db = rusqlite_orm::database::builder::DatabaseConnectionBuilder::default()
        .enable_foreign_keys()
        .build("percentages_migration")
        .unwrap();
    let ddls = schema_ddls();
    db.create_schema(&ddls[..9]).await.unwrap();
    db.run_in_connection(async move |conn| {
        conn.execute_batch(
            "INSERT INTO ACTIVITY (date, name, sport, sub_sport, total_elapsed_time) VALUES
                 (1, 'First', 10, 20, 60), (2, 'Second', 10, 20, 60);
             INSERT INTO ACTIVITY_STEP
                 (activity, idx, kind, exercise_category, exercise_id, reps, weight, pr) VALUES
                 (1, 0, 'Exercise', 28, 0, 1, 1000, false),
                 (2, 0, 'Exercise', 28, 0, 5, 800, false),
                 (2, 1, 'Rest', NULL, NULL, NULL, NULL, false);",
        )?;
        Ok(())
    })
    .await
    .unwrap();

    db.create_schema(&ddls).await.unwrap();

    let steps: Vec<ActivityStep> = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStepRepository::select().fetch_in(conn).await?)
        })
        .await
        .unwrap();
    let mut percentages: Vec<_> = steps
        .into_iter()
        .map(|s| (s.activity, s.idx, s.intensity, s.performance))
        .collect();
    percentages.sort_unstable();
    assert_eq!(
        percentages,
        [
            (1, 0, Some(100), Some(100)),
            (2, 0, Some(80), Some(90)),
            (2, 1, None, None)
        ]
    );
}

#[tokio::test]
async fn the_body_metrics_are_kept_as_body_composition() {
    let db = rusqlite_orm::database::builder::DatabaseConnectionBuilder::default()
        .enable_foreign_keys()
        .build("body_composition")
        .unwrap();
    let ddls = schema_ddls();
    db.create_schema(&ddls[..15]).await.unwrap();
    db.run_in_connection(async move |conn| {
        conn.execute_batch(
            "INSERT INTO BODY_METRIC (date, weight, muscle_mass, fat_ratio, water_ratio)
                 VALUES (1, 805, 621, 18.5, 55);",
        )?;
        Ok(())
    })
    .await
    .unwrap();
    db.create_schema(&ddls).await.unwrap();

    let entries = db
        .run_in_connection(async |conn| Ok(BodyComposition::get_by_range(conn, None).await?))
        .await
        .unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!((entries[0].weight, entries[0].muscle_mass), (805, 621));
    assert_eq!(entries[0].fat_ratio, 18.5);
}
