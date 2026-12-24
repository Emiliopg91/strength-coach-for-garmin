use std::{
    path::PathBuf,
    sync::{Arc, Mutex, RwLock},
};

use rusqlite_orm::{dao::Repository, database::DatabasePool};
use rustyfit::profile::typedef::{Intensity, MesgNum};
use tauri::{AppHandle, Listener, test::MockRuntime};
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        activities::Activity,
        devices::{Device, DeviceRepository},
        user::{DistanceUnit, Gender, User, UserKey, WeightUnit},
        workouts::{
            Workout, WorkoutRepository,
            device::{DeviceStatus, WorkoutDevice, WorkoutDeviceRepository},
            planning::{WorkoutPlanning, WorkoutPlanningRepository},
            step::{StepType, WorkoutStep},
        },
    },
    dto::prompts::PromptKind,
    dto::{
        activities::{ActivityStepDto, ActivityUpdate},
        app::Settings,
        body::{BodyCompositionItem, BodyMeasurementsItem},
        exercises::ProgressionSuggestion,
    },
    fit::{parser::FitParser, writer::FitWriter},
    garmin::{connect::ConnectClient, mtp::MtpClient},
    logic::garmin::helpers::connect::profile::lacks_user_data,
    logic::user as user_logic,
    logic::{
        activities, app, body, exercises, garmin,
        prompts::{
            self,
            helpers::requests::{AppPrompter, Prompts},
        },
        report, workouts,
    },
    tests::common,
    utils::events::{
        ActivitiesAdded, ActivityLocationUpdate, AddedWorkoutSteps, BodyCompositionAdded,
        ConnectLogged, DeviceConnected, DeviceDisconnected, DeviceDiscovered, FinishLoading,
        ProgressionsAvailable, PromptRequested, StartLoading, UserChanged,
    },
    utils::{
        constants,
        time::{local_midnight, today_local_midnight},
        translations::Languages,
        weight::from_kg,
    },
};

const BENCH: (u16, u16) = (0, 1);

/// State of the real app over an in-memory database, without reaching the keyring nor the USB
/// devices. The events sent to the frontend are kept in `emitted`.
struct TestApp {
    pool: DatabasePool,
    settings: SettingsLock,
    connect: ConnectHandle,
    mtp: MtpLock,
    prompts: Prompts,
    /// Of a mock app, which records the events it gets in `emitted`
    handle: AppHandle<MockRuntime>,
    /// Name and JSON payload of each event
    emitted: Arc<Mutex<Vec<(String, String)>>>,
}

impl TestApp {
    /// Events emitted so far, oldest first, with their JSON payload.
    fn emitted(&self) -> Vec<(String, String)> {
        self.emitted.lock().unwrap().clone()
    }
}

async fn test_app() -> TestApp {
    let pool = common::test_db().await;
    let settings = SettingsLock::new(RwLock::new(Settings::load(&pool).await));
    let prompts = Prompts::default();
    let emitted = Arc::new(Mutex::new(Vec::new()));
    let handle = common::mock_handle();
    for name in [
        ActivitiesAdded::NAME,
        ActivityLocationUpdate::NAME,
        AddedWorkoutSteps::NAME,
        BodyCompositionAdded::NAME,
        ConnectLogged::NAME,
        DeviceConnected::NAME,
        DeviceDisconnected::NAME,
        DeviceDiscovered::NAME,
        FinishLoading::NAME,
        ProgressionsAvailable::NAME,
        PromptRequested::NAME,
        StartLoading::NAME,
        UserChanged::NAME,
    ] {
        let emitted = emitted.clone();
        handle.listen_any(name, move |event| {
            let payload = event.payload().to_string();
            emitted.lock().unwrap().push((name.to_string(), payload));
        });
    }
    let prompter = AppPrompter::new(prompts.clone(), handle.clone());
    TestApp {
        pool,
        settings,
        connect: ConnectHandle::new(ConnectClient::new(|_| {}, prompter)),
        mtp: MtpLock::new(tokio::sync::Mutex::new(MtpClient::default())),
        prompts,
        handle,
        emitted,
    }
}

fn step(idx: u16, kind: Intensity, weight: f32, reps: u16) -> WorkoutStep {
    WorkoutStep::active(
        0,
        idx,
        kind,
        Some(BENCH),
        from_kg(weight),
        Some(reps),
        None,
        None,
    )
}

fn workout(name: &str, steps: Vec<WorkoutStep>) -> Workout {
    Workout {
        id: 0,
        name: name.to_string(),
        enabled: true,
        notes: None,
        connect_id: None,
        connect_created_time: None,
        steps,
        progression: true,
        auto_notes: true,
        deleted: false,
    }
}

async fn save_workout(app: &TestApp, edit: bool, workout: Workout) {
    workouts::save_workout(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        edit,
        workout,
    )
    .await
    .unwrap();
}

async fn workout_id(app: &TestApp, name: &str) -> u16 {
    common::workout_id_in(&app.pool, name).await
}

async fn workout_steps(app: &TestApp, name: &str) -> Vec<WorkoutStep> {
    let id = workout_id(app, name).await;
    workouts::get_workout_details(&app.pool, &app.settings, id)
        .await
        .unwrap()
        .steps
}

async fn insert_activity(app: &TestApp, date: u32, reps: u16, weight: f32) {
    app.pool
        .run_in_transaction(async move |tx| {
            let mut activity = common::activity(date);
            activity.steps = vec![common::set(date, 0, BENCH, reps, weight)];
            common::insert_activity(tx, activity).await;
            Ok(())
        })
        .await
        .unwrap();
}

// App

#[tokio::test]
async fn settings_are_read_and_updated_in_memory_and_database() {
    let app = test_app().await;
    user_logic::update_user_value(&app.pool, &app.settings, UserKey::DistanceUnit, "Miles")
        .await
        .unwrap();

    let settings = user_logic::get_settings(&app.settings).await;
    assert!(matches!(settings.distance_unit, DistanceUnit::Miles));
    assert!(matches!(
        Settings::load(&app.pool).await.distance_unit,
        DistanceUnit::Miles
    ));
}

#[tokio::test]
async fn only_plans_to_come_not_done_are_pending_for_connect() {
    const DAY: u32 = 86_400;
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let workout = workout_id(&app, "Push").await;
    let today = 100 * DAY;

    let pending = app
        .pool
        .run_in_transaction(async move |tx| {
            common::insert_activity(tx, common::activity(today + 3600)).await;
            for (date, activity, connect_id) in [
                (today - DAY, None, None),
                (today, Some(today + 3600), None),
                (today + DAY, None, None),
                (today + 2 * DAY, None, Some("1".to_string())),
            ] {
                WorkoutPlanningRepository::insert()
                    .item(&mut WorkoutPlanning {
                        date,
                        workout,
                        activity,
                        connect_id,
                        deleted: false,
                        workout_obj: None,
                    })
                    .execute_in(tx)
                    .await?;
            }
            Ok(WorkoutPlanning::get_pending_connect(tx, today).await?)
        })
        .await
        .unwrap();

    assert_eq!(pending, [(today + DAY, workout)]);
}

#[tokio::test]
async fn translations_contain_the_step_kinds() {
    let app = test_app().await;
    let translations = app::get_translations(&app.settings).await.unwrap();

    for key in [
        "step_type_warmup",
        "step_type_cooldown",
        "step_type_recovery",
        "step_type_other",
    ] {
        assert!(translations.contains_key(key), "{key}");
    }
}

// Body composition

#[tokio::test]
async fn body_composition_is_added_listed_and_deleted() {
    let app = test_app().await;
    let composition = BodyCompositionItem {
        date: 1_700_000_000,
        weight: 80.0,
        fat_ratio: 15.0,
        muscle_mass: 60.0,
        water_ratio: 55.0,
    };
    let settings = &app.settings;

    body::add_body_composition(&app.pool, settings, composition)
        .await
        .unwrap();
    let listed = body::get_body_composition(&app.pool, settings)
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].weight, 80.0);

    // Stored at local midnight, the listed date is the one to delete by
    body::delete_body_composition(&app.pool, settings, listed[0].date)
        .await
        .unwrap();
    assert!(
        body::get_body_composition(&app.pool, settings)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn body_measurements_are_saved_replaced_and_deleted() {
    let app = test_app().await;
    let settings = &app.settings;
    let save = |measurements| body::save_body_measurements(&app.pool, settings, measurements);
    let day = local_midnight(1_700_000_000).unwrap();

    save(BodyMeasurementsItem {
        date: 1_700_000_000,
        chest: Some(104.0),
        waist: Some(82.54),
        ..Default::default()
    })
    .await
    .unwrap();
    // Later on the same day
    save(BodyMeasurementsItem {
        date: 1_700_000_100,
        waist: Some(82.5),
        thigh: Some(58.3),
        ..Default::default()
    })
    .await
    .unwrap();
    let listed = body::get_body_measurements(&app.pool, settings)
        .await
        .unwrap();
    assert_eq!(
        listed,
        [BodyMeasurementsItem {
            date: day,
            waist: Some(82.5),
            thigh: Some(58.3),
            ..Default::default()
        }]
    );

    body::delete_body_measurements(&app.pool, settings, day)
        .await
        .unwrap();
    assert!(
        body::get_body_measurements(&app.pool, settings)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn report_has_the_body_measurements_of_its_period_oldest_first() {
    let app = test_app().await;
    let day = 24 * 60 * 60;
    let first = local_midnight(1_700_000_000).unwrap();
    for (days, waist) in [(0, 84.0), (10, 83.0), (20, 82.0)] {
        body::save_body_measurements(
            &app.pool,
            &app.settings,
            BodyMeasurementsItem {
                date: first + days * day,
                waist: Some(waist),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    }

    let data = report::get_report_data(&app.pool, &app.settings, first, first + 15 * day)
        .await
        .unwrap();
    let waists: Vec<_> = data.body_measurements.iter().map(|g| g.waist).collect();
    assert_eq!(waists, [Some(84.0), Some(83.0)]);
}

// Connect

#[tokio::test]
async fn connect_starts_logged_out_and_logout_never_fails() {
    let app = test_app().await;
    let client = &app.connect;

    assert_eq!(garmin::connect_logged_user(client).await, Ok(None));
    assert_eq!(garmin::connect_logout(client).await, Ok(()));
}

// Devices

/// Registers an unplugged USB device "watch" and queues the workout `id` on it.
async fn queue_on_watch(app: &TestApp, id: u16) {
    app.pool
        .run_in_transaction(async move |tx| {
            DeviceRepository::insert()
                .item(&mut Device {
                    serial: "watch".to_string(),
                    model: "model".to_string(),
                    name: "model".to_string(),
                    last_activity_sync: None,
                    last_body_composition_sync: None,
                    usb: true,
                    connect: false,
                    strength_workout: true,
                })
                .execute_in(tx)
                .await?;
            Ok(())
        })
        .await
        .unwrap();
    garmin::send_to_device(&app.pool, &app.settings, &app.mtp, id, "watch")
        .await
        .unwrap();
}

/// Previous name of the workout `id` by device, of every device entry.
async fn previous_names(app: &TestApp, id: u16) -> Vec<(String, Option<String>)> {
    let mut entries: Vec<_> = WorkoutDeviceRepository::select()
        .fetch(&app.pool)
        .await
        .unwrap()
        .into_iter()
        .filter(|e| e.workout == id)
        .map(|e| (e.device, e.previous_name))
        .collect();
    entries.sort();
    entries
}

#[tokio::test]
async fn renamed_workout_keeps_its_id_and_records_the_old_name_on_usb_devices() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    queue_on_watch(&app, id).await;

    let mut renamed = workout("Push A", vec![step(0, Intensity::ACTIVE, 60.0, 10)]);
    renamed.id = id;
    save_workout(&app, true, renamed).await;

    assert_eq!(workout_id(&app, "Push A").await, id);
    assert_eq!(
        previous_names(&app, id).await,
        [
            (constants::CONNECT_DEVICE_SERIAL.to_string(), None),
            ("watch".to_string(), Some("Push".to_string())),
        ]
    );

    // Renamed again before plugging the watch: its file is still the first one
    let mut renamed = workout("Push B", vec![step(0, Intensity::ACTIVE, 60.0, 10)]);
    renamed.id = id;
    save_workout(&app, true, renamed).await;
    assert_eq!(
        previous_names(&app, id).await[1],
        ("watch".to_string(), Some("Push".to_string()))
    );

    // Queuing it again keeps the name of the file on the device
    garmin::send_to_device(&app.pool, &app.settings, &app.mtp, id, "watch")
        .await
        .unwrap();
    assert_eq!(
        previous_names(&app, id).await[1],
        ("watch".to_string(), Some("Push".to_string()))
    );
}

#[tokio::test]
async fn saved_workout_is_pending_for_connect_once_the_command_returns() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;

    // Marked in the command's own transaction, not by the background upload
    let status: Vec<_> = WorkoutDeviceRepository::select()
        .fetch(&app.pool)
        .await
        .unwrap()
        .into_iter()
        .filter(|e| e.workout == id && e.device == constants::CONNECT_DEVICE_SERIAL)
        .map(|e| e.status)
        .collect();
    assert_eq!(status, [DeviceStatus::PendingUpload]);
}

#[tokio::test]
async fn workout_name_of_another_workout_is_rejected() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    save_workout(
        &app,
        false,
        workout("Pull", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let pull = workout_id(&app, "Pull").await;

    let mut renamed = workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]);
    renamed.id = pull;
    let edit = workouts::save_workout(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        true,
        renamed,
    )
    .await;
    let create = workouts::save_workout(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;

    assert!(edit.is_err());
    assert!(create.is_err());
    assert_eq!(workout_id(&app, "Pull").await, pull);
}

fn workout_file(test: &str, workout: &Workout) -> PathBuf {
    let path = std::env::temp_dir().join(format!("gtrs-test-{test}-{}.fit", std::process::id()));
    FitWriter::from(workout)
        .write(&path, Languages::English, WeightUnit::Kilograms)
        .unwrap();
    path
}

async fn import_workouts(app: &TestApp, files: &[PathBuf]) -> usize {
    let count = workouts::import_workouts(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        files.to_vec(),
    )
    .await
    .unwrap();
    for file in files {
        std::fs::remove_file(file).unwrap();
    }
    count
}

#[tokio::test]
async fn several_workouts_are_imported_leaving_out_the_invalid_ones() {
    let app = test_app().await;
    let bench = || step(0, Intensity::ACTIVE, 60.0, 10);
    save_workout(&app, false, workout("Push", vec![bench()])).await;
    let push = workout_id(&app, "Push").await;
    let mut unknown = bench();
    unknown.ex_cat = Some(60_000);

    let garbage =
        std::env::temp_dir().join(format!("gtrs-test-wk-garbage-{}.fit", std::process::id()));
    std::fs::write(&garbage, b"not a fit file").unwrap();
    let files = [
        workout_file("wk-taken", &workout("Push", vec![bench(), bench()])),
        garbage,
        workout_file("wk-pull", &workout("Pull", vec![bench()])),
        workout_file("wk-pull-again", &workout("Pull", vec![bench()])),
        workout_file("wk-unknown", &workout("Unknown", vec![unknown])),
        workout_file("wk-empty", &workout("Empty", vec![])),
        workout_file("wk-legs", &workout("Legs", vec![bench()])),
    ];
    assert_eq!(import_workouts(&app, &files).await, 2);

    let mut names: Vec<String> = workouts::get_workout_list(&app.pool, &app.settings)
        .await
        .unwrap()
        .into_iter()
        .map(|w| w.name)
        .filter(|n| !n.is_empty())
        .collect();
    names.sort();
    assert_eq!(names, ["Legs", "Pull", "Push"]);
    // The stored one is left as it was
    assert_eq!(workout_id(&app, "Push").await, push);
    assert_eq!(workout_steps(&app, "Push").await.len(), 1);
}

#[tokio::test]
async fn exported_workout_is_imported_back_the_same() {
    let app = test_app().await;
    let mut noted = step(0, Intensity::ACTIVE, 62.5, 10);
    noted.notes = Some("Slow".to_string());
    let steps = vec![
        noted,
        WorkoutStep::rest(0, 1, Some(90), None),
        WorkoutStep::repeat(0, 2, 0, 4),
    ];
    save_workout(&app, false, workout("Legs", steps)).await;
    let id = workout_id(&app, "Legs").await;
    let path = std::env::temp_dir().join(format!(
        "gtrs-test-workout-export-{}.fit",
        std::process::id()
    ));
    workouts::export_workout(&app.pool, &app.settings, id, path.clone())
        .await
        .unwrap();

    // Imported where its name is free
    let other = test_app().await;
    assert_eq!(import_workouts(&other, &[path]).await, 1);

    let summary = |steps: &[WorkoutStep]| -> Vec<_> {
        steps
            .iter()
            .map(|s| {
                (
                    s.kind.clone(),
                    s.ex_cat.zip(s.ex_id),
                    s.weight,
                    s.reps.flatten(),
                    s.time.flatten(),
                    s.begin_idx,
                    s.notes.clone(),
                )
            })
            .collect()
    };
    assert_eq!(
        summary(&workout_steps(&other, "Legs").await),
        summary(&workout_steps(&app, "Legs").await)
    );
}

#[tokio::test]
async fn planning_export_holds_the_plans_from_today_on_not_done() {
    let app = test_app().await;
    let today = today_local_midnight().unwrap();
    let path = std::env::temp_dir().join(format!("gtrs-test-planning-{}.fit", std::process::id()));
    let export = || workouts::export_planning(&app.pool, &app.settings, path.clone());
    assert!(export().await.is_err());

    const DAY: u32 = 86_400;
    app.pool
        .run_in_transaction(async move |tx| {
            let mut ids = Vec::new();
            for (name, created) in [("Synced", Some(1_793_401_668)), ("Local", None)] {
                let mut wk = workout(name, vec![step(0, Intensity::ACTIVE, 60.0, 10)]);
                wk.connect_created_time = created;
                ids.push(Workout::store(tx, &wk, false).await?);
            }
            common::insert_activity(tx, common::activity(today + 3600)).await;
            for (date, workout, activity) in [
                (today - DAY, ids[0], None),
                (today, ids[0], None),
                (today + DAY, ids[1], None),
                (today + 2 * DAY, ids[0], Some(today + 3600)),
                (today + 60 * DAY, ids[0], None),
            ] {
                WorkoutPlanningRepository::insert()
                    .item(&mut WorkoutPlanning {
                        date,
                        workout,
                        activity,
                        connect_id: None,
                        deleted: false,
                        workout_obj: None,
                    })
                    .execute_in(tx)
                    .await?;
            }
            Ok(())
        })
        .await
        .unwrap();
    export().await.unwrap();

    let data = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    let fit = rustyfit::Decoder::new()
        .decode(embedded_io_adapters::std::FromStd::new(data.as_slice()))
        .unwrap()
        .unwrap();
    let schedules = fit
        .messages
        .iter()
        .filter(|m| m.num == MesgNum::SCHEDULE)
        .count();
    // Neither the past one, nor the done one, nor the one of the workout out of Connect
    assert_eq!(schedules, 2);
}

#[tokio::test]
async fn deleting_a_plan_twice_is_harmless() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    let today = today_local_midnight().unwrap();
    workouts::add_planned_workout(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        vec![today],
        id,
    )
    .await
    .unwrap();
    assert_eq!(
        workouts::get_planned_workouts(&app.pool)
            .await
            .unwrap()
            .len(),
        1
    );

    for _ in 0..2 {
        workouts::remove_planned_workout(
            &app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            today,
            id,
        )
        .await
        .unwrap();
        assert!(
            workouts::get_planned_workouts(&app.pool)
                .await
                .unwrap()
                .is_empty()
        );
    }
}

#[tokio::test]
async fn plans_are_rescheduled_keeping_those_missed() {
    const DAY: u32 = 86_400;
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    let today = today_local_midnight().unwrap();
    app.pool
        .run_in_transaction(async move |tx| {
            common::insert_activity(tx, common::activity(today + 3600)).await;
            for date in [today - DAY, today, today + DAY] {
                WorkoutPlanning::insert_or_ignore(tx, date, id).await?;
            }
            WorkoutPlanning::set_schedule_id(tx, today, id, "123").await?;
            WorkoutPlanningRepository::insert()
                .item(&mut WorkoutPlanning {
                    date: today + 5 * DAY,
                    workout: id,
                    activity: Some(today + 3600),
                    connect_id: None,
                    deleted: false,
                    workout_obj: None,
                })
                .execute_in(tx)
                .await?;
            Ok(())
        })
        .await
        .unwrap();
    let reschedule = |from, to| {
        workouts::reschedule_planned_workout(
            &app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            from,
            id,
            to,
        )
    };

    // Onto a day that has it, onto the past, one not planned and one done
    for (from, to) in [
        (today, today + DAY),
        (today, today),
        (today, today - 2 * DAY),
        (today + 9 * DAY, today + 10 * DAY),
        (today + 5 * DAY, today + 10 * DAY),
    ] {
        assert!(reschedule(from, to).await.is_err());
    }
    reschedule(today, today + 2 * DAY).await.unwrap();
    reschedule(today - DAY, today + 3 * DAY).await.unwrap();

    let (mut dates, queued) = app
        .pool
        .run_in_connection(async |conn| {
            let plans = WorkoutPlanning::get_all(conn).await?;
            let dates: Vec<_> = plans.iter().map(|p| p.date).collect();
            Ok((dates, WorkoutPlanning::get_deleted_schedules(conn).await?))
        })
        .await
        .unwrap();
    dates.sort();
    assert_eq!(
        dates,
        [
            today - DAY,
            today + DAY,
            today + 2 * DAY,
            today + 3 * DAY,
            today + 5 * DAY
        ]
    );
    assert_eq!(queued, ["123"]);
}

#[tokio::test]
async fn plan_deleted_and_added_again_keeps_its_schedule_unless_removed() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    let today = today_local_midnight().unwrap();

    app.pool
        .run_in_transaction(async move |tx| {
            WorkoutPlanning::insert_or_ignore(tx, today, id).await?;
            WorkoutPlanning::set_schedule_id(tx, today, id, "123").await?;
            let plan = WorkoutPlanning::get(tx, today, id).await?.unwrap();
            plan.remove(tx).await?;
            assert!(WorkoutPlanning::get(tx, today, id).await?.is_none());
            assert!(WorkoutPlanning::get_all(tx).await?.is_empty());
            assert!(WorkoutPlanning::get_next(tx, Some(today)).await?.is_none());

            assert!(WorkoutPlanning::insert_or_ignore(tx, today, id).await?);
            let plan = WorkoutPlanning::get(tx, today, id).await?.unwrap();
            assert_eq!(plan.connect_id.as_deref(), Some("123"));
            assert!(WorkoutPlanning::get_deleted_schedules(tx).await?.is_empty());
            assert!(!WorkoutPlanning::insert_or_ignore(tx, today, id).await?);

            // Added again while Connect was removing the schedule: it has to be sent again
            WorkoutPlanning::forget_schedule(tx, "123").await?;
            assert_eq!(
                WorkoutPlanning::get_pending_connect(tx, today).await?,
                [(today, id)]
            );
            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn deleted_plans_scheduled_on_connect_are_queued_until_removed() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    let today = today_local_midnight().unwrap();
    let tomorrow = today + 86_400;

    // Only the one of today was sent to Connect
    app.pool
        .run_in_transaction(async move |tx| {
            WorkoutPlanning::insert_or_ignore(tx, today, id).await?;
            WorkoutPlanning::insert_or_ignore(tx, tomorrow, id).await?;
            Ok(WorkoutPlanning::set_schedule_id(tx, today, id, "123").await?)
        })
        .await
        .unwrap();
    for date in [today, tomorrow] {
        workouts::remove_planned_workout(
            &app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            date,
            id,
        )
        .await
        .unwrap();
    }

    let (queued, left) = app
        .pool
        .run_in_transaction(async |tx| {
            let queued = WorkoutPlanning::get_deleted_schedules(tx).await?;
            WorkoutPlanning::forget_schedule(tx, "123").await?;
            Ok((queued, WorkoutPlanning::get_deleted_schedules(tx).await?))
        })
        .await
        .unwrap();
    assert_eq!(queued, ["123"]);
    assert!(left.is_empty());
}

#[tokio::test]
async fn deleting_a_workout_keeps_its_activities_and_queues_its_copies() {
    let app = test_app().await;
    for name in ["Push", "Pull"] {
        save_workout(
            &app,
            false,
            workout(name, vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
        )
        .await;
    }
    let id = workout_id(&app, "Push").await;
    let other = workout_id(&app, "Pull").await;
    let today = today_local_midnight().unwrap();
    let done = today - 86_400 + 3600;
    app.pool
        .run_in_transaction(async move |tx| {
            DeviceRepository::insert()
                .item(&mut Device {
                    serial: "watch".to_string(),
                    model: "model".to_string(),
                    name: "model".to_string(),
                    last_activity_sync: None,
                    last_body_composition_sync: None,
                    usb: true,
                    connect: false,
                    strength_workout: true,
                })
                .execute_in(tx)
                .await?;
            WorkoutDevice::insert_or_ignore(tx, id, "watch").await?;
            WorkoutDevice::insert_or_ignore(tx, other, "watch").await?;
            WorkoutDevice::set_previous_name(tx, id, "Old push").await?;

            let mut stored = Workout::get(tx, id).await?.unwrap();
            stored.connect_id = Some("77".to_string());
            stored.set_connect_keys(tx).await?;

            let mut activity = common::activity(done);
            activity.workout = Some(id);
            common::insert_activity(tx, activity).await;

            for (date, workout) in [(today, id), (today + 86_400, id), (today, other)] {
                WorkoutPlanning::insert_or_ignore(tx, date, workout).await?;
            }
            Ok(WorkoutPlanning::set_schedule_id(tx, today, id, "123").await?)
        })
        .await
        .unwrap();

    // Deleting it again does nothing
    for _ in 0..2 {
        workouts::delete_workout(
            &app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            &app.handle,
            id,
        )
        .await
        .unwrap();
    }

    app.pool
        .run_in_connection(async move |conn| {
            assert!(Workout::get(conn, id).await?.is_none());
            assert!(Workout::get(conn, other).await?.is_some());
            let plans = WorkoutPlanning::get_all(conn).await?;
            assert_eq!(plans.len(), 1);
            assert_eq!(plans[0].workout, other);
            let activity = Activity::get_by_dates(conn, &[done.into()]).await?;
            assert_eq!(activity.len(), 1);
            assert_eq!(activity[0].workout, None);

            assert_eq!(WorkoutPlanning::get_deleted_schedules(conn).await?, ["123"]);
            assert_eq!(Workout::get_deleted_connect_ids(conn).await?, ["77"]);
            assert_eq!(
                WorkoutDevice::get_deleted(conn, "watch").await?,
                [(id, "Push".to_string(), Some("Old push".to_string()))]
            );
            // Not taken for one just disabled
            assert!(
                WorkoutDevice::get_by_status(conn, "watch", DeviceStatus::PendingDelete)
                    .await?
                    .iter()
                    .all(|(workout, _)| *workout != id)
            );
            Ok(())
        })
        .await
        .unwrap();

    // Its name can be used again meanwhile
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    assert_ne!(workout_id(&app, "Push").await, id);

    // Kept until its copies and schedules are gone
    app.pool
        .run_in_connection(async move |conn| {
            Workout::clear_deleted_connect_id(conn, "77").await?;
            Workout::purge_deleted(conn).await?;
            assert!(
                WorkoutRepository::select_by_id_in(conn, id)
                    .await?
                    .is_some()
            );
            WorkoutDevice::remove(conn, id, "watch").await?;
            Workout::purge_deleted(conn).await?;
            assert!(
                WorkoutRepository::select_by_id_in(conn, id)
                    .await?
                    .is_some()
            );
            WorkoutPlanning::forget_schedule(conn, "123").await?;
            Workout::purge_deleted(conn).await?;
            assert!(
                WorkoutRepository::select_by_id_in(conn, id)
                    .await?
                    .is_none()
            );
            assert_eq!(Workout::get_all(conn).await?.len(), 2);
            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn workout_for_an_unplugged_device_is_left_pending() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    app.pool
        .run_in_transaction(async move |tx| {
            DeviceRepository::insert()
                .item(&mut Device {
                    serial: "watch".to_string(),
                    model: "model".to_string(),
                    name: "model".to_string(),
                    last_activity_sync: None,
                    last_body_composition_sync: None,
                    usb: true,
                    connect: false,
                    strength_workout: true,
                })
                .execute_in(tx)
                .await?;
            Ok(())
        })
        .await
        .unwrap();

    let id = workout_id(&app, "Push").await;
    garmin::send_to_device(&app.pool, &app.settings, &app.mtp, id, "watch")
        .await
        .unwrap();

    let entries = WorkoutDeviceRepository::select()
        .fetch(&app.pool)
        .await
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .all(|e| e.status == DeviceStatus::PendingUpload)
    );
    // Saved while logged out, so it is also left pending of upload to Connect
    assert!(entries.iter().any(|e| e.device == "watch"));
    assert!(
        entries
            .iter()
            .any(|e| e.device == constants::CONNECT_DEVICE_SERIAL)
    );

    let registered = garmin::get_registered_devices(&app.pool).await.unwrap();
    assert_eq!(registered.len(), 1);
}

// Exercises

#[tokio::test]
async fn applying_a_progression_leaves_warmups_untouched() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout(
            "Push",
            vec![
                step(0, Intensity::WARMUP, 40.0, 15),
                step(1, Intensity::ACTIVE, 100.0, 8),
            ],
        ),
    )
    .await;

    exercises::apply_progression_suggestion(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        BENCH.0,
        BENCH.1,
        ProgressionSuggestion {
            weight: 1020,
            reps: 8,
            stall: false,
        },
    )
    .await
    .unwrap();

    let steps = workout_steps(&app, "Push").await;
    assert_eq!(steps[0].kind, StepType::Warmup);
    assert_eq!(steps[0].weight, Some(400));
    assert_eq!(steps[0].reps.flatten(), Some(15));
    assert_eq!(steps[1].weight, Some(1020));
}

#[tokio::test]
async fn applied_progression_skips_workouts_without_progression() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 100.0, 8)]),
    )
    .await;
    let mut fixed = workout("Fixed", vec![step(0, Intensity::ACTIVE, 100.0, 8)]);
    fixed.progression = false;
    save_workout(&app, false, fixed).await;

    exercises::apply_progression_suggestion(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        BENCH.0,
        BENCH.1,
        ProgressionSuggestion {
            weight: 1020,
            reps: 8,
            stall: false,
        },
    )
    .await
    .unwrap();

    assert_eq!(workout_steps(&app, "Push").await[0].weight, Some(1020));
    assert_eq!(workout_steps(&app, "Fixed").await[0].weight, Some(1000));
}

async fn set_status(app: &TestApp, weight: f32, reps: u16) -> Result<(), String> {
    exercises::set_progression_status(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        BENCH.0,
        BENCH.1,
        weight,
        reps,
    )
    .await
}

async fn bench_load(app: &TestApp, name: &str) -> (Option<u16>, Option<u16>) {
    let step = workout_steps(app, name).await.remove(0);
    (step.weight, step.reps.flatten())
}

#[tokio::test]
async fn setting_a_heavier_progression_raises_the_lighter_steps() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Heavy", vec![step(0, Intensity::ACTIVE, 100.0, 8)]),
    )
    .await;
    save_workout(
        &app,
        false,
        workout("Light", vec![step(0, Intensity::ACTIVE, 80.0, 12)]),
    )
    .await;

    set_status(&app, 105.0, 6).await.unwrap();

    assert_eq!(bench_load(&app, "Heavy").await, (Some(1050), Some(6)));
    assert_eq!(bench_load(&app, "Light").await, (Some(1050), Some(6)));
}

#[tokio::test]
async fn setting_a_lighter_progression_lowers_the_heavier_steps_only() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Heavy", vec![step(0, Intensity::ACTIVE, 100.0, 8)]),
    )
    .await;
    save_workout(
        &app,
        false,
        workout("Light", vec![step(0, Intensity::ACTIVE, 80.0, 12)]),
    )
    .await;

    set_status(&app, 90.0, 10).await.unwrap();

    assert_eq!(bench_load(&app, "Heavy").await, (Some(900), Some(10)));
    assert_eq!(bench_load(&app, "Light").await, (Some(800), Some(12)));
    let status = exercises::get_progression_status(&app.pool, BENCH.0, BENCH.1)
        .await
        .unwrap();
    assert_eq!(
        status,
        Some(ProgressionSuggestion {
            weight: 900,
            reps: 10,
            stall: false
        })
    );
}

#[tokio::test]
async fn setting_the_progression_of_an_unprogrammed_exercise_fails() {
    let app = test_app().await;

    assert!(set_status(&app, 100.0, 8).await.is_err());
    assert!(
        exercises::get_progression_status(&app.pool, BENCH.0, BENCH.1)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn setting_the_progression_without_reps_fails() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 100.0, 8)]),
    )
    .await;

    assert!(set_status(&app, 100.0, 0).await.is_err());
    assert_eq!(bench_load(&app, "Push").await, (Some(1000), Some(8)));
}

#[tokio::test]
async fn progression_status_ignores_workouts_without_progression() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 100.0, 8)]),
    )
    .await;
    let mut fixed = workout("Fixed", vec![step(0, Intensity::ACTIVE, 120.0, 10)]);
    fixed.progression = false;
    save_workout(&app, false, fixed).await;

    let status = exercises::get_progression_status(&app.pool, BENCH.0, BENCH.1)
        .await
        .unwrap();
    assert_eq!(
        status,
        Some(ProgressionSuggestion {
            weight: 1000,
            reps: 8,
            stall: false
        })
    );
}

#[tokio::test]
async fn workout_progression_flag_is_stored_and_kept_on_edit() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 100.0, 8)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    let details = || async {
        workouts::get_workout_details(&app.pool, &app.settings, id)
            .await
            .unwrap()
    };
    assert!(details().await.progression);

    workouts::set_workout_progression(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        &app.handle,
        id,
        false,
    )
    .await
    .unwrap();
    assert!(!details().await.progression);
    // Nothing was trained, so no exercise has a progression pending
    assert_eq!(
        app.emitted(),
        [(ProgressionsAvailable::NAME.to_string(), "false".to_string())]
    );

    let mut edited = workout("Push", vec![step(0, Intensity::ACTIVE, 105.0, 8)]);
    edited.id = id;
    edited.progression = false;
    save_workout(&app, true, edited).await;
    assert!(!details().await.progression);
}

#[tokio::test]
async fn progression_status_ignores_warmups() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout(
            "Push",
            vec![
                step(0, Intensity::WARMUP, 120.0, 15),
                step(1, Intensity::ACTIVE, 100.0, 8),
            ],
        ),
    )
    .await;

    let status = exercises::get_progression_status(&app.pool, BENCH.0, BENCH.1)
        .await
        .unwrap();
    assert_eq!(
        status,
        Some(ProgressionSuggestion {
            weight: 1000,
            reps: 8,
            stall: false
        })
    );
}

#[tokio::test]
async fn exercise_notes_are_trimmed_and_empty_ones_removed() {
    let app = test_app().await;
    let settings = &app.settings;
    let save = async |notes: &str| {
        exercises::save_exercise_notes(
            &app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            BENCH.0,
            BENCH.1,
            notes,
        )
        .await
        .unwrap();
        exercises::get_exercise_details(&app.pool, settings, BENCH.0, BENCH.1)
            .await
            .unwrap()
            .notes
    };

    assert_eq!(save("  Slow  ").await.as_deref(), Some("Slow"));
    assert_eq!(save("   ").await, None);
}

#[tokio::test]
async fn catalog_lists_the_seeded_exercises() {
    let app = test_app().await;
    let catalog = exercises::get_exercises_catalog(&app.pool).await.unwrap();

    assert!(catalog[&BENCH.0].iter().any(|e| e.id == BENCH.1));
}

// Report

#[tokio::test]
async fn report_of_an_empty_range_is_empty() {
    let app = test_app().await;
    insert_activity(&app, 1_700_000_000, 10, 60.0).await;

    let data = report::get_report_data(&app.pool, &app.settings, 1, 2)
        .await
        .unwrap();

    assert!(data.activities.is_empty());
    assert!(data.exercises.is_empty());
    assert!(data.body_composition.is_empty());
}

async fn set_user_value(pool: &DatabasePool, key: UserKey, value: &str) {
    let value = value.to_string();
    pool.run_in_transaction(async move |tx| Ok(User::set(tx, key, value).await?))
        .await
        .unwrap();
}

#[tokio::test]
async fn report_carries_the_user_data_of_the_profile() {
    let app = test_app().await;
    set_user_value(&app.pool, UserKey::Gender, "Female").await;
    set_user_value(&app.pool, UserKey::Height, "165").await;

    let data = report::get_report_data(&app.pool, &app.settings, 1, 2)
        .await
        .unwrap();

    assert_eq!(data.user.name, *constants::PROFILE_NAME);
    assert_eq!(data.user.gender, Some(Gender::Female));
    assert_eq!(data.user.height, Some(165));
    assert_eq!(data.user.birth_date, None);
}

#[tokio::test]
async fn report_lists_the_activities_with_sets_not_hidden_from_it_whatever_their_stats() {
    let app = test_app().await;
    let (counted, hidden_stats, hidden_report, no_sets) =
        (1_700_000_000, 1_700_100_000, 1_700_200_000, 1_700_300_000);
    insert_activity(&app, counted, 10, 60.0).await;
    insert_activity(&app, hidden_stats, 8, 70.0).await;
    insert_activity(&app, hidden_report, 6, 80.0).await;
    app.pool
        .run_in_transaction(async move |tx| {
            common::insert_activity(tx, common::activity(no_sets)).await;
            Ok(())
        })
        .await
        .unwrap();
    set_hide_stats(&app, hidden_stats, true).await;
    activities::set_activity_hide_report(&app.pool, &app.settings, hidden_report, true)
        .await
        .unwrap();

    let data = report::get_report_data(&app.pool, &app.settings, counted, no_sets)
        .await
        .unwrap();

    let dates: Vec<u32> = data.activities.iter().map(|a| a.timestamp).collect();
    assert_eq!(dates, vec![counted, hidden_stats]);
    assert_eq!(data.exercises.len(), 1);
    let bench = &data.exercises[0];
    assert_eq!(bench.workouts.len(), 2);
    let weights: Vec<Option<f32>> = bench
        .workouts
        .iter()
        .flat_map(|w| &bench.activities[w].series)
        .map(|s| s.weight)
        .collect();
    assert_eq!(weights, vec![Some(60.0), Some(70.0)]);
}

// Activities

#[tokio::test]
async fn activity_changes_are_saved_and_records_recomputed() {
    let app = test_app().await;
    let date = 1_700_000_000;
    insert_activity(&app, date, 10, 60.0).await;
    let settings = &app.settings;

    let listed = activities::get_activities(&app.pool, settings, None)
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);

    let details = activities::get_activity_details(&app.pool, settings, &app.connect, date)
        .await
        .unwrap();
    let mut sets: Vec<ActivityStepDto> = details.steps;
    sets[0].weight = Some(70.0);
    sets[0].reps_ref = Some(12);
    sets[0].weight_ref = Some(72.5);

    let notes = Some("Felt strong".to_string());
    activities::save_activity_notes(&app.pool, settings, &app.connect, &app.mtp, date, notes)
        .await
        .unwrap();
    // Saving the sets leaves the notes as they are
    activities::save_activity_sets(
        &app.pool,
        settings,
        &app.connect,
        &app.mtp,
        &app.handle,
        ActivityUpdate {
            timestamp: date,
            sets,
        },
    )
    .await
    .unwrap();

    let details = activities::get_activity_details(&app.pool, settings, &app.connect, date)
        .await
        .unwrap();
    assert_eq!(details.steps[0].weight, Some(70.0));
    assert_eq!(details.steps[0].reps_ref, Some(12));
    assert_eq!(details.steps[0].weight_ref, Some(72.5));
    assert_eq!(details.notes, "Felt strong");

    let records = exercises::get_exercises(&app.pool, settings).await.unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].weight, 70.0);
}

#[tokio::test]
async fn activity_rpe_and_feeling_are_set_independently() {
    let app = test_app().await;
    let date = 1_700_000_000;
    insert_activity(&app, date, 10, 60.0).await;
    let settings = &app.settings;

    activities::set_activity_rpe(&app.pool, &app.connect, settings, date, Some(7))
        .await
        .unwrap();
    let details = activities::get_activity_details(&app.pool, settings, &app.connect, date)
        .await
        .unwrap();
    assert_eq!(details.rpe, Some(7));
    assert_eq!(details.feeling, None);

    activities::set_activity_feeling(&app.pool, &app.connect, settings, date, Some(3))
        .await
        .unwrap();
    activities::set_activity_rpe(&app.pool, &app.connect, settings, date, None)
        .await
        .unwrap();
    let details = activities::get_activity_details(&app.pool, settings, &app.connect, date)
        .await
        .unwrap();
    assert_eq!(details.rpe, None);
    assert_eq!(details.feeling, Some(3));
}

async fn set_hide_stats(app: &TestApp, date: u32, hide: bool) {
    activities::set_activity_hide_stats(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        &app.handle,
        date,
        hide,
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn hidden_activity_leaves_the_records_and_history_until_shown_again() {
    let app = test_app().await;
    let (older, newer) = (1_700_000_000, 1_700_100_000);
    insert_activity(&app, older, 10, 60.0).await;
    insert_activity(&app, newer, 5, 80.0).await;
    let settings = &app.settings;

    set_hide_stats(&app, newer, true).await;

    // Still stored and viewable
    let details = activities::get_activity_details(&app.pool, settings, &app.connect, newer)
        .await
        .unwrap();
    assert!(details.hide_stats);
    assert_eq!(details.steps.len(), 1);
    assert!(!details.steps[0].pr);

    let records = exercises::get_exercises(&app.pool, settings).await.unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!((records[0].weight, records[0].date), (60.0, older));
    let history = exercises::get_exercise_details(&app.pool, settings, BENCH.0, BENCH.1)
        .await
        .unwrap();
    assert_eq!(history.workouts.len(), 1);

    set_hide_stats(&app, newer, false).await;

    let records = exercises::get_exercises(&app.pool, settings).await.unwrap();
    assert_eq!((records[0].weight, records[0].date), (80.0, newer));
    let history = exercises::get_exercise_details(&app.pool, settings, BENCH.0, BENCH.1)
        .await
        .unwrap();
    assert_eq!(history.workouts.len(), 2);
}

#[tokio::test]
async fn hidden_activity_is_listed_in_its_workout_but_left_out_of_the_averages() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;

    let (counted, hidden) = (1_700_000_000, 1_700_100_000);
    app.pool
        .run_in_transaction(async move |tx| {
            for (date, reps, weight, time) in [(counted, 10, 60.0, 3000), (hidden, 5, 100.0, 600)] {
                let mut activity = common::activity(date);
                activity.workout = Some(id);
                activity.timer_time = time;
                activity.steps = vec![common::set(date, 0, BENCH, reps, weight)];
                common::insert_activity(tx, activity).await;
            }
            Ok(())
        })
        .await
        .unwrap();
    set_hide_stats(&app, hidden, true).await;

    let details = workouts::get_workout_details(&app.pool, &app.settings, id)
        .await
        .unwrap();
    assert_eq!(details.activities.len(), 2);
    assert!(
        details
            .activities
            .iter()
            .any(|a| a.date == hidden && a.hide_stats)
    );
    assert_eq!(details.activity_count, 1);
    assert_eq!(details.avg_time, 3000);
    assert_eq!(details.avg_volume, 600.0);
}

#[tokio::test]
async fn workout_activities_carry_their_estimated_time() {
    let app = test_app().await;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    let (planned, free, empty) = (1_700_000_000, 1_700_100_000, 1_700_200_000);

    app.pool
        .run_in_transaction(async move |tx| {
            let rest = |date, duration, duration_ref| {
                let mut rest = common::set(date, 1, BENCH, 0, 0.0);
                (rest.ex_cat, rest.ex_id) = (None, None);
                (rest.reps, rest.weight) = (None, None);
                (rest.duration, rest.duration_ref) = (Some(duration), duration_ref);
                rest.kind = StepType::Rest;
                rest
            };
            // 4 s per rep, the pace for the next activities
            let mut set = common::set(planned, 0, BENCH, 5, 60.0);
            (set.reps_ref, set.duration) = (Some(10), Some(20));
            let mut free_set = common::set(free, 0, BENCH, 10, 60.0);
            // Its own pace doesn't count
            free_set.duration = Some(100);
            // Without exercise, at the default pace
            let mut other_set = common::set(free, 2, BENCH, 3, 0.0);
            (other_set.ex_cat, other_set.ex_id) = (None, None);
            other_set.kind = StepType::Warmup;

            for (date, steps) in [
                (planned, vec![set, rest(planned, 12, Some(90))]),
                (free, vec![free_set, rest(free, 70, None), other_set]),
                (empty, vec![]),
            ] {
                let mut activity = common::activity(date);
                activity.workout = Some(id);
                activity.steps = steps;
                common::insert_activity(tx, activity).await;
            }
            Ok(())
        })
        .await
        .unwrap();

    let details = workouts::get_workout_details(&app.pool, &app.settings, id)
        .await
        .unwrap();
    let time_ref = |date| {
        let activity = details.activities.iter().find(|a| a.date == date);
        activity.unwrap().time_ref
    };
    // The plan: 10 reps at 4.5 s, the exercise wasn't performed before, and 90 s of rest
    assert_eq!(time_ref(planned), 135);
    // Nothing planned, as done: 10 reps at 4 s, 70 s of rest and 3 reps at 4.5 s
    assert_eq!(time_ref(free), 124);
    assert_eq!(time_ref(empty), 0);
}

#[tokio::test]
async fn heatmap_is_available_without_activities() {
    let app = test_app().await;

    assert!(activities::get_heatmap_data(&app.pool).await.is_ok());
}

// Workouts

#[tokio::test]
async fn workouts_are_saved_edited_and_toggled() {
    let app = test_app().await;
    let settings = &app.settings;
    save_workout(
        &app,
        false,
        workout("Push", vec![step(0, Intensity::ACTIVE, 60.0, 10)]),
    )
    .await;
    let id = workout_id(&app, "Push").await;
    let mut edited = workout(
        "Push",
        vec![
            step(0, Intensity::WARMUP, 20.0, 15),
            step(1, Intensity::ACTIVE, 60.0, 10),
        ],
    );
    edited.id = id;
    save_workout(&app, true, edited).await;
    assert_eq!(workout_steps(&app, "Push").await.len(), 2);
    assert_eq!(workout_id(&app, "Push").await, id);

    workouts::set_workout_status(&app.pool, &app.settings, &app.connect, &app.mtp, id, false)
        .await
        .unwrap();

    let listed = workouts::get_workout_list(&app.pool, settings)
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert!(!listed[0].enabled);
    assert!(listed[0].has_steps);
}

#[tokio::test]
async fn stored_activity_is_written_as_fit() {
    let app = test_app().await;
    let date = 1_700_000_000;
    insert_activity(&app, date, 10, 60.0).await;
    let path = std::env::temp_dir().join(format!(
        "gtrs-test-activity-download-{}.fit",
        std::process::id()
    ));

    activities::helpers::edit::write_activity_fit(
        &app.pool,
        date,
        path.clone(),
        Languages::English,
        WeightUnit::Kilograms,
    )
    .await
    .unwrap();
    let written = FitParser::from_file(&path).and_then(Activity::try_from);
    let _ = std::fs::remove_file(&path);
    let written = written.unwrap();

    assert_eq!(written.date, date);
    assert_eq!(written.steps.len(), 1);
    assert_eq!(written.steps[0].reps, Some(10));
    assert_eq!(written.steps[0].weight, Some(600));
    assert_eq!(written.steps[0].ex_cat, Some(BENCH.0));
    assert_eq!(written.steps[0].ex_id, Some(BENCH.1));
}

#[tokio::test]
async fn missing_activity_fails_to_write_as_fit() {
    let app = test_app().await;
    let path = std::env::temp_dir().join(format!(
        "gtrs-test-activity-download-missing-{}.fit",
        std::process::id()
    ));

    let res = activities::helpers::edit::write_activity_fit(
        &app.pool,
        1,
        path.clone(),
        Languages::English,
        WeightUnit::Kilograms,
    )
    .await;

    assert!(res.is_err());
    assert!(!path.exists());
}

#[test]
fn activity_file_name_is_date_then_name() {
    let date = chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 4, 10, 37, 58)
        .unwrap()
        .timestamp() as u32;

    assert_eq!(
        activities::helpers::edit::activity_file_name(date, "Progresion 1 - Pierna"),
        "2026-11-04 Progresion 1 - Pierna.fit"
    );
    assert_eq!(
        activities::helpers::edit::activity_file_name(date, "Push/Pull"),
        "2026-11-04 Push-Pull.fit"
    );
    assert_eq!(
        activities::helpers::edit::activity_file_name(date, "  "),
        "2026-11-04.fit"
    );
}

#[tokio::test]
async fn prompt_resolves_with_the_answer() {
    let app = test_app().await;
    let (prompts, handle) = (app.prompts.clone(), app.handle.clone());

    let pending = tauri::async_runtime::spawn(async move {
        prompts::helpers::requests::request_prompt(
            &prompts,
            &handle,
            PromptKind::ConnectMfa,
            None,
            None,
        )
        .await
    });
    // The first prompt gets id 0, answered once the request has registered it
    while prompts::answer_prompt(&app.prompts, 0, Some(vec!["123456".into()])).is_err() {
        std::thread::yield_now();
    }

    assert_eq!(pending.await.unwrap(), Some(vec!["123456".to_string()]));
}

#[tokio::test]
async fn prompt_resolves_to_none_when_cancelled() {
    let app = test_app().await;
    let (prompts, handle) = (app.prompts.clone(), app.handle.clone());

    let pending = tauri::async_runtime::spawn(async move {
        prompts::helpers::requests::request_prompt(
            &prompts,
            &handle,
            PromptKind::SudoPassword,
            None,
            None,
        )
        .await
    });
    while prompts::answer_prompt(&app.prompts, 0, None).is_err() {
        std::thread::yield_now();
    }

    assert_eq!(pending.await.unwrap(), None);
}

#[tokio::test]
async fn answering_an_unknown_prompt_fails() {
    let app = test_app().await;
    assert!(prompts::answer_prompt(&app.prompts, 42, None).is_err());
}

#[tokio::test]
async fn activities_to_compare_come_in_order_with_their_sets() {
    let app = test_app().await;
    let (older, newer) = (1_700_000_000, 1_700_100_000);
    insert_activity(&app, older, 10, 60.0).await;
    insert_activity(&app, newer, 5, 80.0).await;

    let compared =
        activities::get_activities_to_compare(&app.pool, &app.settings, vec![newer, older])
            .await
            .unwrap();

    let dates: Vec<u32> = compared.iter().map(|a| a.timestamp).collect();
    assert_eq!(dates, [newer, older]);
    assert!(compared.iter().all(|a| !a.steps.is_empty()));
    assert!(
        compared
            .iter()
            .all(|a| a.laps.is_empty() && a.coordinates.is_empty())
    );
}

#[tokio::test]
async fn connect_is_only_asked_for_the_user_data_while_some_is_missing() {
    let app = test_app().await;
    assert!(lacks_user_data(&app.pool).await);

    set_user_value(&app.pool, UserKey::Gender, "Male").await;
    set_user_value(&app.pool, UserKey::Height, "178").await;
    assert!(lacks_user_data(&app.pool).await);

    set_user_value(&app.pool, UserKey::BirthDate, "1990-05-07").await;
    assert!(!lacks_user_data(&app.pool).await);
}
