//! A realistic use of the app over months of training, the workload of the PGO profile `just pgo`
//! gathers: the app spends its time importing activities and reading and aggregating hundreds of
//! them. Every argument is deserialized and every result serialized as the IPC does on their way
//! from and to the frontend.
//!
//! The release binary runs it with `--pgo-workload <fixtures dir>`, built exactly as the release:
//! the profile names each Rust function after its crate, which cargo hashes from the features and
//! targets of the build, so the profile of a test binary matches nothing of the release one. The
//! workload test runs it too, so it keeps working.

use std::{
    path::{Path, PathBuf},
    sync::RwLock,
    time::Duration,
};

use rusqlite_orm::database::{
    DatabasePool,
    builder::{DatabaseConnectionBuilder, JournalMode, Synchronous},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{workout::Workout, workout_planning::WorkoutPlanning},
    dto::{activities::ActivityUpdate, app::Settings, body_metrics::BodyMetricListItem},
    fit::FitFile,
    garmin::{connect::ConnectClient, mtp::MtpClient},
    logic::{
        activities::{self, helpers::import::import_file_list, helpers::import::parse_files},
        body_metrics,
        events::EventSink,
        exercises,
        prompts::helpers::requests::{AppPrompter, Prompts},
        report, workouts,
    },
    schema_ddls,
    utils::isolation::isolate,
};

/// Every recorded activity among the fixtures: strength, cardio and outdoor ones with a track.
const FIXTURES: [&str; 12] = [
    "strength_1",
    "strength_2",
    "strength_3",
    "strength_4",
    "strength_5",
    "strength_6",
    "strength_free",
    "strength_swapped",
    "indoor_biking",
    "walk_buenos_aires",
    "walk_kyoto",
    "walk_oslo",
];

/// Weeks of training imported, each with a copy of every fixture: about 300 activities.
const WEEKS: u32 = 26;

const DAY: u32 = 24 * 60 * 60;
const WEEK: u32 = 7 * DAY;

/// Runs the workload on a new database in the temporary folder, opened as the app opens its own,
/// with Garmin Connect off. Returns the exit code of the binary.
pub fn run_from_cli(fixtures: Option<&String>) -> i32 {
    let Some(fixtures) = fixtures else {
        eprintln!("Usage: --pgo-workload <fixtures dir>");
        return 1;
    };
    // Before any client exists: the workload edits activities and workouts, which would reach the
    // Garmin Connect account and the watch of the user, and shows notifications
    isolate();

    let db_file = std::env::temp_dir().join(format!("pgo-workload-{}.db", std::process::id()));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    runtime.block_on(async {
        let pool = DatabaseConnectionBuilder::default()
            .location(db_file.clone())
            .busy_timeout(Duration::from_secs(8))
            .connection_timeout(Duration::from_secs(5))
            .pool_size(5)
            .min_idle(2)
            .enable_foreign_keys()
            .journal_mode(JournalMode::Wal)
            .synchronous(Synchronous::Normal)
            .build("pgo")
            .expect("workload database");
        pool.create_schema(&schema_ddls())
            .await
            .expect("schema creation");
        run(&pool, Path::new(fixtures)).await;
    });
    drop(runtime);

    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(PathBuf::from(format!("{}{suffix}", db_file.display())));
    }
    println!("PGO workload done");
    0
}

fn fixture_files(dir: &Path) -> Vec<FitFile> {
    FIXTURES
        .iter()
        .map(|name| {
            let path = dir.join(format!("{name}.fit"));
            FitFile::read(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
        })
        .collect()
}

/// Imports the fixtures once per week, oldest week first and one transaction each, as syncs do.
/// Each copy is moved `weeks_ago` back and lifts a bit less the further back it is, so records and
/// progressions keep moving.
async fn import_weeks(pool: &DatabasePool, files: &[FitFile]) {
    for weeks_ago in (0..WEEKS).rev() {
        let mut parsed = parse_files(files);
        let offset = weeks_ago * WEEK;
        let scale = 1.0 - weeks_ago as f32 / 100.0;
        // An hour apart, as some fixtures are variants of the same session
        for (i, activity) in parsed.activities.iter_mut().enumerate() {
            activity.date -= offset + i as u32 * 3600;
            for step in &mut activity.steps {
                step.activity = activity.date;
                step.weight = step.weight.map(|w| (f32::from(w) * scale) as u16);
            }
            for lap in &mut activity.laps {
                lap.activity = activity.date;
            }
            if let Some(data) = &mut activity.data {
                data.activity = activity.date;
            }
        }
        let imported = pool
            .run_in_transaction(async move |tx| Ok(import_file_list(tx, parsed).await?))
            .await
            .unwrap();
        assert!(imported.failed.is_empty());
        assert_eq!(imported.activities.len(), FIXTURES.len());
    }
}

/// Serialized as the IPC sends it, so the profile covers the serialization too.
fn sent<T: Serialize>(value: T) -> T {
    assert!(!serde_json::to_string(&value).unwrap().is_empty());
    value
}

/// Received as the IPC passes an argument to its command, deserialized from a reference to its
/// JSON value, so the profile covers the deserialization too.
fn received<T: Serialize + DeserializeOwned>(value: T) -> T {
    let json = serde_json::to_value(&value).unwrap();
    T::deserialize(&json).unwrap()
}

/// `received` for the `&str` arguments, which borrow from the JSON value.
fn received_str(json: &Value) -> &str {
    <&str>::deserialize(json).unwrap()
}

/// Imports months of training into `pool`, an empty database with the schema, then browses every
/// tab and edits activities, workouts and exercises as the frontend does. Panics on any failure.
pub(crate) async fn run(pool: &DatabasePool, fixtures: &Path) {
    let settings = SettingsLock::new(RwLock::new(Settings::load(pool).await));
    let events = EventSink::new(|_| Ok(()));
    let prompter = AppPrompter::new(Prompts::default(), events.clone());
    let connect = ConnectHandle::new(ConnectClient::new(|_| {}, prompter));
    let mtp = MtpLock::new(tokio::sync::Mutex::new(MtpClient {}));

    let files = fixture_files(fixtures);
    import_weeks(pool, &files).await;

    for week in 0..WEEKS {
        body_metrics::add_body_measures(
            pool,
            &settings,
            received(BodyMetricListItem {
                date: 1_700_000_000 + week * WEEK,
                weight: 80.0 - week as f32 / 10.0,
                fat_ratio: 15.0,
                muscle_mass: 60.0,
                water_ratio: 55.0,
            }),
        )
        .await
        .unwrap();
    }
    sent(
        body_metrics::get_body_measures(pool, &settings)
            .await
            .unwrap(),
    );

    // Activities tab and home screen
    let listed = sent(
        activities::get_activities(pool, &settings, received(None))
            .await
            .unwrap(),
    );
    assert_eq!(listed.len(), FIXTURES.len() * WEEKS as usize);
    for item in listed.iter().step_by(5) {
        sent(
            activities::get_activity_details(pool, &settings, &connect, received(item.timestamp))
                .await
                .unwrap(),
        );
    }
    sent(
        activities::get_activities(pool, &settings, received(Some(5)))
            .await
            .unwrap(),
    );
    sent(activities::get_heatmap_data(pool).await.unwrap());
    let latest = listed.iter().map(|a| a.timestamp).max().unwrap();
    for days in [7, 30, 90] {
        sent(
            activities::get_muscle_sets(pool, received(latest - days * DAY))
                .await
                .unwrap(),
        );
    }

    // Exercises tab, with the progressions of each exercise
    let exercises_list = sent(exercises::get_exercises(pool, &settings).await.unwrap());
    assert!(!exercises_list.is_empty());
    for ex in &exercises_list {
        sent(
            exercises::get_exercise_details(
                pool,
                &settings,
                received(ex.category),
                received(ex.id),
            )
            .await
            .unwrap(),
        );
        sent(
            exercises::get_progression_status(pool, ex.category, ex.id)
                .await
                .unwrap(),
        );
        sent(
            exercises::get_progression_suggestion(pool, ex.category, ex.id)
                .await
                .unwrap(),
        );
    }
    sent(exercises::get_exercises_catalog(pool).await.unwrap());
    exercises::available_any_progression_suggestions(pool).await;

    // Workouts tab, with the workouts the activities followed planned for the coming weeks
    let workout_list = sent(workouts::get_workout_list(pool, &settings).await.unwrap());
    assert!(!workout_list.is_empty());
    let ids: Vec<u16> = workout_list.iter().map(|w| w.id).collect();
    pool.run_in_transaction(async move |tx| {
        for (i, id) in ids.iter().enumerate() {
            for week in 0..4 {
                WorkoutPlanning::insert_or_ignore(tx, latest + (week * 7 + i as u32) * DAY, *id)
                    .await?;
            }
        }
        Ok(())
    })
    .await
    .unwrap();
    for workout in &workout_list {
        sent(
            workouts::get_workout_details(pool, &settings, received(workout.id))
                .await
                .unwrap(),
        );
    }
    sent(
        workouts::get_percent_load_bases(pool, &settings)
            .await
            .unwrap(),
    );
    sent(workouts::get_planned_workouts(pool).await.unwrap());
    sent(workouts::get_next_planned_workout(pool).await.unwrap());

    // Report of the last month, the last quarter and the whole period
    for days in [30, 90, WEEKS * 7] {
        sent(
            report::get_report_data(
                pool,
                &settings,
                received(latest - days * DAY),
                received(latest + DAY),
            )
            .await
            .unwrap(),
        );
    }

    // Edits, with the payloads the frontend sends back: whole activities and workouts
    for item in listed.iter().step_by(10) {
        let details = activities::get_activity_details(pool, &settings, &connect, item.timestamp)
            .await
            .unwrap();
        activities::save_activity_changes(
            pool,
            &settings,
            &connect,
            &mtp,
            &events,
            received(ActivityUpdate {
                timestamp: item.timestamp,
                sets: details.steps,
                notes: Some(details.notes),
            }),
        )
        .await
        .unwrap();
        activities::set_activity_rpe(
            pool,
            &connect,
            &settings,
            received(item.timestamp),
            received(Some(7)),
        )
        .await
        .unwrap();
    }
    for workout in &workout_list {
        let details = workouts::get_workout_details(pool, &settings, workout.id)
            .await
            .unwrap();
        let edited = Workout {
            id: details.id,
            name: details.name,
            enabled: details.enabled,
            notes: details.notes,
            connect_id: None,
            connect_created_time: None,
            steps: details.steps,
            progression: details.progression,
        };
        workouts::save_workout(
            pool,
            &settings,
            &connect,
            &mtp,
            received(true),
            received(edited),
        )
        .await
        .unwrap();
    }
    workouts::add_planned_workout(
        pool,
        &settings,
        &connect,
        &mtp,
        received((5..9).map(|week| latest + week * WEEK).collect()),
        received(workout_list[0].id),
    )
    .await
    .unwrap();
    for ex in exercises_list.iter().take(5) {
        let details = exercises::get_exercise_details(pool, &settings, ex.category, ex.id)
            .await
            .unwrap();
        let reps = Value::from(details.reps_range);
        exercises::set_exercise_progression_parameters(
            pool,
            &settings,
            &connect,
            &mtp,
            (received(ex.category), received(ex.id)),
            received_str(&reps),
            received(details.prog_weight),
        )
        .await
        .unwrap();
        let notes = Value::from("Keep the elbows tucked");
        exercises::save_exercise_notes(
            pool,
            &settings,
            &connect,
            &mtp,
            ex.category,
            ex.id,
            received_str(&notes),
        )
        .await
        .unwrap();
        if let Some(suggestion) = exercises::get_progression_suggestion(pool, ex.category, ex.id)
            .await
            .unwrap()
        {
            exercises::apply_progression_suggestion(
                pool,
                &settings,
                &connect,
                &mtp,
                ex.category,
                ex.id,
                received(suggestion),
            )
            .await
            .unwrap();
        }
    }
}
