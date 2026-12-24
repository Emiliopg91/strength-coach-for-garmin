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
use tauri::{
    AppHandle,
    test::{MockRuntime, mock_app},
};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        equipment::EquipmentKind,
        workouts::{Workout, planning::WorkoutPlanning},
    },
    dto::{
        activities::{ActivityListItem, ActivityUpdate},
        app::Settings,
        body::BodyCompositionItem,
        equipment::{EquipmentUpdate, ExerciseLoading},
        exercises::ExerciseListItem,
        workouts::{WorkoutDetails, WorkoutListItem},
    },
    fit::FitFile,
    garmin::{connect::ConnectClient, mtp::MtpClient},
    logic::{
        activities::{self, helpers::import::import_file_list, helpers::import::parse_files},
        body, equipment, exercises,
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

/// The state the commands get, as the app holds it.
struct App<'a> {
    pool: &'a DatabasePool,
    settings: SettingsLock,
    /// Of a mock app: the events go nowhere
    handle: AppHandle<MockRuntime>,
    connect: ConnectHandle,
    mtp: MtpLock,
}

/// Imports months of training into `pool`, an empty database with the schema, then browses every
/// tab and edits activities, workouts and exercises as the frontend does. Panics on any failure.
pub(crate) async fn run(pool: &DatabasePool, fixtures: &Path) {
    let mock = mock_app();
    let prompter = AppPrompter::new(Prompts::default(), mock.handle().clone());
    let app = App {
        pool,
        settings: SettingsLock::new(RwLock::new(Settings::load(pool).await)),
        connect: ConnectHandle::new(ConnectClient::new(|_| {}, prompter)),
        mtp: MtpLock::new(tokio::sync::Mutex::new(MtpClient::default())),
        handle: mock.handle().clone(),
    };

    import_weeks(pool, &fixture_files(fixtures)).await;
    add_body_composition(&app).await;

    let listed = browse_activities(&app).await;
    let latest = listed.iter().map(|a| a.timestamp).max().unwrap();
    let exercises_list = browse_exercises(&app).await;
    let workout_list = browse_workouts(&app, latest).await;
    view_reports(&app, latest).await;
    // Before the edits, so they generate the plate notes again
    let zone = equip_gym(&app, &exercises_list).await;
    assign_zone(&app, &workout_list, zone).await;
    recalculate_notes(&app, &workout_list).await;

    edit_activities(&app, &listed).await;
    edit_workouts(&app, &workout_list, latest).await;
    edit_exercises(&app, &exercises_list).await;
}

/// A weight measure per week, then the body composition tab.
async fn add_body_composition(app: &App<'_>) {
    for week in 0..WEEKS {
        body::add_body_composition(
            app.pool,
            &app.settings,
            received(BodyCompositionItem {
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
        body::get_body_composition(app.pool, &app.settings)
            .await
            .unwrap(),
    );
}

/// Activities tab and home screen. Returns every activity listed.
async fn browse_activities(app: &App<'_>) -> Vec<ActivityListItem> {
    let listed = sent(
        activities::get_activities(app.pool, &app.settings, received(None))
            .await
            .unwrap(),
    );
    assert_eq!(listed.len(), FIXTURES.len() * WEEKS as usize);
    for item in listed.iter().step_by(5) {
        sent(
            activities::get_activity_details(
                app.pool,
                &app.settings,
                &app.connect,
                received(item.timestamp),
            )
            .await
            .unwrap(),
        );
    }
    sent(
        activities::get_activities(app.pool, &app.settings, received(Some(5)))
            .await
            .unwrap(),
    );
    sent(activities::get_heatmap_data(app.pool).await.unwrap());
    let latest = listed.iter().map(|a| a.timestamp).max().unwrap();
    for days in [7, 30, 90] {
        sent(
            activities::get_muscle_sets(app.pool, received(latest - days * DAY))
                .await
                .unwrap(),
        );
    }
    listed
}

/// Exercises tab, with the progressions of each exercise. Returns every exercise listed.
async fn browse_exercises(app: &App<'_>) -> Vec<ExerciseListItem> {
    let exercises_list = sent(
        exercises::get_exercises(app.pool, &app.settings)
            .await
            .unwrap(),
    );
    assert!(!exercises_list.is_empty());
    for ex in &exercises_list {
        sent(
            exercises::get_exercise_details(
                app.pool,
                &app.settings,
                received(ex.category),
                received(ex.id),
            )
            .await
            .unwrap(),
        );
        sent(
            exercises::get_progression_status(app.pool, ex.category, ex.id)
                .await
                .unwrap(),
        );
        sent(
            exercises::get_progression_suggestion(app.pool, ex.category, ex.id)
                .await
                .unwrap(),
        );
    }
    sent(exercises::get_exercises_catalog(app.pool).await.unwrap());
    exercises::available_any_progression_suggestions(app.pool).await;
    exercises_list
}

/// Workouts tab, with the workouts the activities followed planned for the four weeks after
/// `latest`. Returns every workout listed.
async fn browse_workouts(app: &App<'_>, latest: u32) -> Vec<WorkoutListItem> {
    let workout_list = sent(
        workouts::get_workout_list(app.pool, &app.settings)
            .await
            .unwrap(),
    );
    assert!(!workout_list.is_empty());
    let ids: Vec<u16> = workout_list.iter().map(|w| w.id).collect();
    app.pool
        .run_in_transaction(async move |tx| {
            for (i, id) in ids.iter().enumerate() {
                for week in 0..4 {
                    WorkoutPlanning::insert_or_ignore(
                        tx,
                        latest + (week * 7 + i as u32) * DAY,
                        *id,
                    )
                    .await?;
                }
            }
            Ok(())
        })
        .await
        .unwrap();
    for workout in &workout_list {
        sent(
            workouts::get_workout_details(app.pool, &app.settings, received(workout.id))
                .await
                .unwrap(),
        );
    }
    sent(
        workouts::get_percent_load_bases(app.pool, &app.settings)
            .await
            .unwrap(),
    );
    sent(workouts::get_planned_workouts(app.pool).await.unwrap());
    sent(workouts::get_next_planned_workout(app.pool).await.unwrap());
    workout_list
}

/// Report of the last month, the last quarter and the whole period up to `latest`.
async fn view_reports(app: &App<'_>, latest: u32) {
    for days in [30, 90, WEEKS * 7] {
        sent(
            report::get_report_data(
                app.pool,
                &app.settings,
                received(latest - days * DAY),
                received(latest + DAY),
            )
            .await
            .unwrap(),
        );
    }
}

/// Adds a zone with the equipment of a home gym and loads every exercise with some of it. Returns the
/// zone.
async fn equip_gym(app: &App<'_>, exercises_list: &[ExerciseListItem]) -> u16 {
    let zone = equipment::save_equipment_zone(app.pool, &app.settings, received(None), "Home")
        .await
        .unwrap();
    for (kind, name, weight, count) in [
        (EquipmentKind::Plate, "", 2000, 2),
        (EquipmentKind::Plate, "", 1000, 4),
        (EquipmentKind::Plate, "", 500, 4),
        (EquipmentKind::Plate, "", 200, 8),
        (EquipmentKind::Plate, "", 100, 10),
        (EquipmentKind::Barbell, "Barbell", 600, 1),
        (EquipmentKind::Dumbbell, "Dumbbell", 200, 3),
        (EquipmentKind::Ballast, "Vest", 125, 16),
    ] {
        equipment::save_equipment(
            app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            received(EquipmentUpdate {
                id: None,
                zone,
                kind,
                name: name.to_string(),
                weight,
                weights: Vec::new(),
                count,
            }),
        )
        .await
        .unwrap();
    }
    let gym = sent(
        equipment::get_equipment(app.pool, &app.settings)
            .await
            .unwrap(),
    );
    let id_of = |kind| gym.iter().find(|e| e.kind == kind).map(|e| e.id);

    for (i, ex) in exercises_list.iter().enumerate() {
        let (bar, ballast) = match i % 4 {
            0 | 1 => (id_of(EquipmentKind::Dumbbell), None),
            2 => (id_of(EquipmentKind::Barbell), None),
            _ => (None, id_of(EquipmentKind::Ballast)),
        };
        equipment::set_exercise_loading(
            app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            received((ex.category, ex.id)),
            received(zone),
            received(Some(ExerciseLoading {
                bar,
                ballast,
                dumbbells: None,
                bands: false,
                plates: false,
            })),
        )
        .await
        .unwrap();
    }
    zone
}

/// Saves every workout with that zone, so their notes are generated.
async fn assign_zone(app: &App<'_>, workout_list: &[WorkoutListItem], zone: u16) {
    for workout in workout_list {
        let details = workouts::get_workout_details(app.pool, &app.settings, workout.id)
            .await
            .unwrap();
        save_details(
            app,
            WorkoutDetails {
                zone: Some(zone),
                ..details
            },
        )
        .await;
    }
}

/// Recalculates the notes of every workout and checks its steps as the editor does.
async fn recalculate_notes(app: &App<'_>, workout_list: &[WorkoutListItem]) {
    let mut generated = 0;
    for workout in workout_list {
        workouts::recalculate_workout_notes(
            app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            received(workout.id),
        )
        .await
        .unwrap();
        let details = workouts::get_workout_details(app.pool, &app.settings, workout.id)
            .await
            .unwrap();
        generated += details
            .steps
            .iter()
            .filter(|s| s.notes.as_deref().is_some_and(|n| n.contains(")---(")))
            .count();
        sent(
            workouts::get_loading_issues(app.pool, received(details.zone), received(details.steps))
                .await
                .unwrap(),
        );
    }
    // Otherwise the solver would be missing from the profile
    assert!(generated > 0);
}

/// Saves one in ten activities as the frontend sends them back, whole, and rates its effort.
async fn edit_activities(app: &App<'_>, listed: &[ActivityListItem]) {
    for item in listed.iter().step_by(10) {
        let details =
            activities::get_activity_details(app.pool, &app.settings, &app.connect, item.timestamp)
                .await
                .unwrap();
        activities::save_activity_sets(
            app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            &app.handle,
            received(ActivityUpdate {
                timestamp: item.timestamp,
                sets: details.steps,
            }),
        )
        .await
        .unwrap();
        activities::save_activity_notes(
            app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            item.timestamp,
            received(Some(details.notes)),
        )
        .await
        .unwrap();
        activities::set_activity_rpe(
            app.pool,
            &app.connect,
            &app.settings,
            received(item.timestamp),
            received(Some(7)),
        )
        .await
        .unwrap();
    }
}

/// Saves a workout as the frontend sends it back, whole.
async fn save_details(app: &App<'_>, details: WorkoutDetails) {
    let edited = Workout {
        id: details.id,
        name: details.name,
        enabled: details.enabled,
        notes: details.notes,
        connect_id: None,
        connect_created_time: None,
        steps: details.steps,
        progression: details.progression,
        zone: details.zone,
        deleted: false,
    };
    workouts::save_workout(
        app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        received(true),
        received(edited),
    )
    .await
    .unwrap();
}

/// Saves every workout as the frontend sends it back, whole, and plans the first one for four more
/// weeks after `latest`.
async fn edit_workouts(app: &App<'_>, workout_list: &[WorkoutListItem], latest: u32) {
    for workout in workout_list {
        let details = workouts::get_workout_details(app.pool, &app.settings, workout.id)
            .await
            .unwrap();
        save_details(app, details).await;
    }
    workouts::add_planned_workout(
        app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        received((5..9).map(|week| latest + week * WEEK).collect()),
        received(workout_list[0].id),
    )
    .await
    .unwrap();
}

/// Sets the progression parameters and notes of the first five exercises, and applies their
/// progression suggestion when there is one.
async fn edit_exercises(app: &App<'_>, exercises_list: &[ExerciseListItem]) {
    for ex in exercises_list.iter().take(5) {
        let details = exercises::get_exercise_details(app.pool, &app.settings, ex.category, ex.id)
            .await
            .unwrap();
        let reps = Value::from(details.reps_range);
        exercises::set_exercise_progression_parameters(
            app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            (received(ex.category), received(ex.id)),
            received_str(&reps),
            received(details.prog_weight),
        )
        .await
        .unwrap();
        let notes = Value::from("Keep the elbows tucked");
        exercises::save_exercise_notes(
            app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            ex.category,
            ex.id,
            received_str(&notes),
        )
        .await
        .unwrap();
        if let Some(suggestion) =
            exercises::get_progression_suggestion(app.pool, ex.category, ex.id)
                .await
                .unwrap()
        {
            exercises::apply_progression_suggestion(
                app.pool,
                &app.settings,
                &app.connect,
                &app.mtp,
                ex.category,
                ex.id,
                received(suggestion),
            )
            .await
            .unwrap();
        }
    }
}
