use std::{collections::BTreeMap, path::PathBuf};

use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, Manager, State};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dto::activities::{
        ActivityDetails, ActivityDraft, ActivityListItem, ActivityUpdate, HeatmapGrid, MuscleSets,
        NewActivity,
    },
    logic::{activities, settings_language},
    utils::translations::translate,
    utils::ui::{ask_open_paths, ask_save_path},
};

// Tauri commands: thin entry points over the logic of each module, which is what tests call
/// Every activity, newest first, flagged with whether it has sets and records. Despite its name,
/// `limit` is the earliest activity date (Unix seconds) to include; `null` lists them all. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_activities(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    limit: Option<i32>,
) -> Result<Vec<ActivityListItem>, String> {
    activities::get_activities(&pool, &settings, limit).await
}

/// Full details of the activity at `timestamp`: sets, laps, heart rate, GPS, speeds and device. If
/// it has no Connect id, looks it up in Connect in the background. On failure, shows a persistent
/// error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_activity_details(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    timestamp: u32,
) -> Result<ActivityDetails, String> {
    activities::get_activity_details(&pool, &settings, &connect, timestamp).await
}

/// The activities at `timestamps`, in that order, to compare them: with their sets, but without
/// heart rate, GPS, speeds nor laps. On failure, shows a persistent error notification and rejects
/// with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_activities_to_compare(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    timestamps: Vec<u32>,
) -> Result<Vec<ActivityDetails>, String> {
    activities::get_activities_to_compare(&pool, &settings, timestamps).await
}

/// Asks where to save the activity at `timestamp` as a FIT file (defaulting to `<date> <name>.fit`
/// in the home dir) and writes it there, notifying the path. Resolves without doing anything if the
/// dialog is cancelled. On failure, shows a persistent error notification and rejects with the
/// message.
#[tauri_rs_ts_ipc::command]
pub async fn download_activity(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    timestamp: u32,
) -> Result<(), String> {
    let default_file = activities::default_activity_file(&pool, timestamp).await;
    let title = translate("select_file_save_fit", settings_language(&settings));
    let Some(file) = ask_save_path(&app, &default_file, "FIT", "fit", &title).await? else {
        return Ok(());
    };
    activities::download_activity(&pool, &settings, timestamp, &file).await
}

/// Deletes the activity at `timestamp` from Connect, when logged in, and from the database,
/// recomputing the records, percentage loads and progression suggestions of its exercises. Emits
/// `progressions_available` and notifies on success. On failure nothing is deleted: shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_activity(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    timestamp: u32,
) -> Result<(), String> {
    activities::delete_activity(&pool, &settings, &connect, &mtp, &app, timestamp).await
}

/// What to register an activity by hand from a workout starts from: its sets in order, with the
/// repeats unrolled and without rests, as if done as planned. On failure, shows a persistent error
/// notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_workout_draft(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    workout: u16,
) -> Result<ActivityDraft, String> {
    activities::get_workout_draft(&pool, &settings, workout).await
}

/// What to register an activity by hand from the one at `timestamp` starts from: its sets as they
/// were done, without rests, and its workout. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_activity_draft(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    timestamp: u32,
) -> Result<ActivityDraft, String> {
    activities::get_activity_draft(&pool, &settings, timestamp).await
}

/// Stores a strength activity registered by hand, only in the app, fulfilling the plan of its
/// workout for that day. Recomputes the records and emits `progressions_available`. On failure,
/// also when it is incomplete, in the future or starts when another one does, shows a persistent
/// error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn create_activity(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    activity: NewActivity,
) -> Result<(), String> {
    activities::create_activity(&pool, &settings, &connect, &mtp, &app, activity).await
}

/// Stores the edited sets (reps, weight, exercise) of an activity and recomputes the records of the
/// exercises involved. Notifies the update, new records and new progression suggestions, emits
/// `progressions_available`, and syncs the sets to Connect in the background. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_activity_sets(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    details: ActivityUpdate,
) -> Result<(), String> {
    activities::save_activity_sets(&pool, &settings, &connect, &mtp, &app, details).await
}

/// Stores the notes of the activity at `timestamp` (blank ones clear them) and syncs them in the
/// background. Notifies the update. On failure, shows a persistent error notification and rejects
/// with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_activity_notes(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    timestamp: u32,
    notes: Option<String>,
) -> Result<(), String> {
    activities::save_activity_notes(&pool, &settings, &connect, &mtp, timestamp, notes).await
}

/// Stores the perceived effort (1-10, `null` clears it) of the activity at `timestamp`, leaving
/// the rest of the activity untouched. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_activity_rpe(
    pool: State<'_, DatabasePool>,
    connect: State<'_, ConnectHandle>,
    settings: State<'_, SettingsLock>,
    timestamp: u32,
    rpe: Option<u8>,
) -> Result<(), String> {
    activities::set_activity_rpe(&pool, &connect, &settings, timestamp, rpe).await
}

/// Sets whether the activity at `timestamp` is left out of the strength stats (records, exercise
/// history, muscle sets, workout volume, progressions, 1RM), keeping it stored and viewable.
/// Recomputes what its exercises derive from their sets, emits `progressions_available` and syncs
/// the workouts whose loads changed. On failure, shows a persistent error notification and rejects
/// with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_activity_hide_stats(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    timestamp: u32,
    hide: bool,
) -> Result<(), String> {
    activities::set_activity_hide_stats(&pool, &settings, &connect, &mtp, &app, timestamp, hide)
        .await
}

/// Sets whether the activity at `timestamp` is left out of the progression report, keeping it
/// stored, viewable and counted for the stats as before. On failure, shows a persistent error
/// notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_activity_hide_report(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    timestamp: u32,
    hide: bool,
) -> Result<(), String> {
    activities::set_activity_hide_report(&pool, &settings, timestamp, hide).await
}

/// Stores the feeling (0-4, `null` clears it) of the activity at `timestamp`, leaving the rest of
/// the activity untouched. On failure, shows a persistent error notification and rejects with the
/// message.
#[tauri_rs_ts_ipc::command]
pub async fn set_activity_feeling(
    pool: State<'_, DatabasePool>,
    connect: State<'_, ConnectHandle>,
    settings: State<'_, SettingsLock>,
    timestamp: u32,
    feeling: Option<u8>,
) -> Result<(), String> {
    activities::set_activity_feeling(&pool, &connect, &settings, timestamp, feeling).await
}

/// Asks for `.fit` files and imports them as activities. Notifies the result (files that failed to
/// parse, activities imported, new records and progressions) and emits `progressions_available`; new
/// activities are geocoded in the background. Resolves to the number of activities imported, `0` if the
/// dialog is cancelled. On failure, shows a persistent error notification and rejects with the
/// message.
#[tauri_rs_ts_ipc::command]
pub async fn import_from_files(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
) -> Result<usize, String> {
    let title = translate("select_files_import", settings_language(&settings));
    let files = ask_open_paths(&app, "FIT", "fit", &title).await?;
    activities::import_from_files(&pool, &settings, &connect, &mtp, &app, files).await
}

/// Imports the `.fit` files dropped on the main window. Not a command: the window event handler
/// calls it.
pub(crate) async fn import_dropped_files(
    app: &AppHandle,
    files: Vec<PathBuf>,
) -> Result<usize, String> {
    activities::import_from_files(
        &app.state::<DatabasePool>(),
        &app.state::<SettingsLock>(),
        &app.state::<ConnectHandle>(),
        &app.state::<MtpLock>(),
        app,
        files,
    )
    .await
}

/// Activity of the last 12 months as a 12x31 grid indexed by month and day (0-based): each cell
/// holds the summed training load, number of current records, number of activities and number of
/// records already beaten of that day.
#[tauri_rs_ts_ipc::command]
pub async fn get_heatmap_data(pool: State<'_, DatabasePool>) -> Result<HeatmapGrid, String> {
    activities::get_heatmap_data(&pool).await
}

/// Exercise sets performed in activities from `since` (Unix seconds) on, added up by muscle name:
/// how many had it as a primary muscle and how many only as a secondary one. Muscles not worked
/// are left out.
#[tauri_rs_ts_ipc::command]
pub async fn get_muscle_sets(
    pool: State<'_, DatabasePool>,
    since: u32,
) -> Result<BTreeMap<String, MuscleSets>, String> {
    activities::get_muscle_sets(&pool, since).await
}
