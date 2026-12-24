use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_log::log::info;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::workouts::{Workout, step::WorkoutStep},
    dto::{
        equipment::LoadingIssue,
        workouts::{PercentLoadBase, WorkoutDetails, WorkoutListItem, WorkoutPlanListItem},
    },
    logic::{settings_language, workouts},
    utils::translations::translate,
    utils::ui::{ask_open_paths, ask_save_path, open_window, print_to_pdf},
};

/// Every workout with its activity stats (count, average time and load, latest date), by name. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_workout_list(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<WorkoutListItem>, String> {
    workouts::get_workout_list(&pool, &settings).await
}

/// The workout `id` with its steps, worked muscles and every activity with its volume. On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_workout_details(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    id: u16,
) -> Result<WorkoutDetails, String> {
    workouts::get_workout_details(&pool, &settings, id).await
}

/// Enables or disables `workout`. Enabling pushes it to the connected USB devices and the Connect
/// devices that have it; disabling removes it from the connected USB devices.
#[tauri_rs_ts_ipc::command]
pub async fn set_workout_status(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    workout: u16,
    status: bool,
) -> Result<(), String> {
    workouts::set_workout_status(&pool, &settings, &connect, &mtp, workout, status).await
}

/// Enables or disables progression for `workout`: suggestions for its exercises and the exercise
/// notes inherited by its steps. Emits `progressions_available`, then re-sends the workout in the
/// background to Connect and the connected USB devices that have it. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_workout_progression(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    workout: u16,
    value: bool,
) -> Result<(), String> {
    workouts::set_workout_progression(&pool, &settings, &connect, &mtp, &app, workout, value).await
}

/// Generates again the automatic notes of `workout` from the equipment of its exercises, even if it's
/// disabled, and notifies whether they changed, or that some can't be loaded. If they did, re-sends it in the background to Connect and
/// the connected USB devices that have it. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn recalculate_workout_notes(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    workout: u16,
) -> Result<(), String> {
    workouts::recalculate_workout_notes(&pool, &settings, &connect, &mtp, workout).await
}

/// Creates `workout`, or replaces the name, notes and steps of the existing one with its id when
/// `edit`, and uploads it to Connect in the background. A renamed workout has its old file deleted
/// from each USB device before the next push there. When editing, it is also pushed to the
/// connected USB devices that have it. Notifies on success. On failure, shows a persistent error
/// notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_workout(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    edit: bool,
    workout: Workout,
) -> Result<(), String> {
    workouts::save_workout(&pool, &settings, &connect, &mtp, edit, workout).await
}

/// Deletes `workout` with its plans, keeping its activities. In the background it is removed from the
/// connected USB devices and from Connect; what can't be reached now is retried later. Notifies on
/// success and emits `progressions_available`. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_workout(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    workout: u16,
) -> Result<(), String> {
    workouts::delete_workout(&pool, &settings, &connect, &mtp, &app, workout).await
}

/// Asks for `.fit` files and stores the workouts in them as new ones, uploading them to Connect in
/// the background. Files without a strength workout, with a name already taken or with exercises
/// missing from the catalog are left out. Notifies the result and each file left out. Resolves to
/// the number of workouts imported, `0` if the dialog is cancelled. On failure, shows a persistent
/// error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_workouts(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
) -> Result<usize, String> {
    let title = translate("select_files_import", settings_language(&settings));
    let files = ask_open_paths(&app, "FIT", "fit", &title).await?;
    workouts::import_workouts(&pool, &settings, &connect, &mtp, files).await
}

/// Asks where to save `workout` as a FIT file (defaulting to `<name>.fit` in the home dir) and
/// writes it there, notifying the path. Resolves without doing anything if the dialog is cancelled.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn export_workout(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    workout: u16,
) -> Result<(), String> {
    let default_file = workouts::default_workout_file(&pool, workout).await;
    let title = translate("select_file_save_fit", settings_language(&settings));
    let Some(file) = ask_save_path(&app, &default_file, "FIT", "fit", &title).await? else {
        return Ok(());
    };
    workouts::export_workout(&pool, &settings, workout, file).await
}

/// Asks where to save the plans from today on not done yet as a FIT schedule file (defaulting to the
/// home dir) and writes it there, notifying the path and how many plans were left out for not being
/// in Connect. Resolves without doing anything if the dialog is cancelled. On failure, or without
/// plans to write, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn export_planning(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<(), String> {
    let default_file = workouts::default_planning_file(&settings);
    let title = translate("select_file_save_fit", settings_language(&settings));
    let Some(file) = ask_save_path(&app, &default_file, "FIT", "fit", &title).await? else {
        return Ok(());
    };
    workouts::export_planning(&pool, &settings, file).await
}

/// Opens the hidden workout window for `workout`. It prints itself to PDF once it calls
/// `workout_print_ready`.
#[tauri_rs_ts_ipc::command]
pub async fn load_workout_page(app: AppHandle, workout: u16) -> Result<(), String> {
    open_window(&app, "workout", Some(&format!("workout={workout}")))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Called by the workout window once rendered: asks where to save the PDF (defaulting to
/// `<workout>.pdf` in the downloads dir, `workout` being its name), prints it there and opens it. The window is closed when
/// done, on cancel or on error.
#[tauri_rs_ts_ipc::command]
pub async fn workout_print_ready(window: WebviewWindow, workout: &str) -> Result<(), String> {
    info!("Workout ready, printing");
    print_to_pdf(window, workout).await
}

/// What can't be loaded with the equipment of `zone`, nothing without one, in a workout with those `steps`, as it is being
/// edited. Percentage loads are resolved as saving it would.
#[tauri_rs_ts_ipc::command]
pub async fn get_loading_issues(
    pool: State<'_, DatabasePool>,
    zone: Option<u16>,
    steps: Vec<WorkoutStep>,
) -> Result<Vec<LoadingIssue>, String> {
    workouts::get_loading_issues(&pool, zone, steps).await
}

/// Ids of the enabled workouts with something that can't be loaded with the equipment of their zone.
#[tauri_rs_ts_ipc::command]
pub async fn get_unloadable_workouts(pool: State<'_, DatabasePool>) -> Result<Vec<u16>, String> {
    workouts::get_unloadable_workouts(&pool).await
}

/// Loads, in kg, the warm-ups of the exercise resolve to at each of `pcts` percent of its 1RM: the
/// heaviest the equipment of `zone` can load without going over it. `null` without a recent 1RM.
#[tauri_rs_ts_ipc::command]
pub async fn get_warmup_loads(
    pool: State<'_, DatabasePool>,
    category: u16,
    id: u16,
    zone: Option<u16>,
    pcts: Vec<u8>,
) -> Result<Vec<Option<f32>>, String> {
    workouts::get_warmup_loads(&pool, category, id, zone, pcts).await
}

/// Current estimated 1RM (best of the last weeks) and weight increment of every exercise with
/// recent loaded sets, to preview the steps loaded with a percentage of it. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_percent_load_bases(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<PercentLoadBase>, String> {
    workouts::get_percent_load_bases(&pool, &settings).await
}

/// List planned workouts.
#[tauri_rs_ts_ipc::command]
pub async fn get_planned_workouts(
    pool: State<'_, DatabasePool>,
) -> Result<Vec<WorkoutPlanListItem>, String> {
    workouts::get_planned_workouts(&pool).await
}

/// Delete planned workout.
#[tauri_rs_ts_ipc::command]
pub async fn delete_planned_workout(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    date: u32,
    workout: u16,
) -> Result<(), String> {
    workouts::remove_planned_workout(&pool, &settings, &connect, &mtp, date, workout).await
}

/// Add planned workout on each of the given days.
#[tauri_rs_ts_ipc::command]
pub async fn add_planned_workout(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    dates: Vec<u32>,
    workout: u16,
) -> Result<(), String> {
    workouts::add_planned_workout(&pool, &settings, &connect, &mtp, dates, workout).await
}

/// Move a planned workout not done yet to another day; a past one is kept and planned again.
#[tauri_rs_ts_ipc::command]
pub async fn reschedule_planned_workout(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    date: u32,
    workout: u16,
    new_date: u32,
) -> Result<(), String> {
    workouts::reschedule_planned_workout(&pool, &settings, &connect, &mtp, date, workout, new_date)
        .await
}

/// get next planned workout.
#[tauri_rs_ts_ipc::command]
pub async fn get_next_planned_workout(
    pool: State<'_, DatabasePool>,
) -> Result<Option<WorkoutPlanListItem>, String> {
    workouts::get_next_planned_workout(&pool).await
}
