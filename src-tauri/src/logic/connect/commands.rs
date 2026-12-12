use rusqlite_orm::database::DatabasePool;
use strength_coach_for_garmin_macros::traced_command;
use tauri::{AppHandle, State};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    logic::{connect, ui::event_sink},
};

/// Downloads and imports the Connect activities of the last 15 days not stored yet. Files that fail
/// to parse are kept as pending; new activities are geocoded in the background. Resolves to the
/// number of activities imported. On failure, shows a persistent error notification and rejects with
/// the message.
#[traced_command]
#[tauri::command]
pub async fn import_from_connect(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
) -> Result<usize, String> {
    let events = event_sink(&app);
    connect::import_from_connect(&pool, &settings, &connect, &mtp, &events).await
}

/// Imports the Connect weight entries logged since the newest stored measurement, skipping dates
/// already stored. Notifies how many were added, if any, and resolves to that number. On
/// failure, shows a persistent error notification and rejects with the message.
#[traced_command]
#[tauri::command]
pub async fn import_weight_from_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<usize, String> {
    connect::import_weight_from_connect(&pool, &settings, &connect).await
}

/// Email of the user logged into Connect, `null` if none.
#[traced_command]
#[tauri::command]
pub async fn connect_logged_user(
    connect: State<'_, ConnectHandle>,
) -> Result<Option<String>, String> {
    connect::connect_logged_user(&connect).await
}

/// Asks for the Connect credentials (and MFA code, if required) through the frontend prompts until
/// the login succeeds or the user cancels. On success, syncs the Connect devices and sends them the
/// pending workouts. Resolves to the logged user, `null` if cancelled.
#[traced_command]
#[tauri::command]
pub async fn connect_login(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Option<String>, String> {
    connect::connect_login(&pool, &settings, &connect, &event_sink(&app)).await
}

/// Logs out of Connect, discarding the stored session.
#[traced_command]
#[tauri::command]
pub async fn connect_logout(connect: State<'_, ConnectHandle>) -> Result<(), String> {
    connect::connect_logout(&connect).await
}

/// Queues `workout` in Connect for delivery to the device `serial`, uploading it first if Connect
/// doesn't have it yet, and registers the pair so later changes are re-sent. Notifies on success.
/// On failure, shows a persistent error notification and rejects with the message.
#[traced_command]
#[tauri::command]
pub async fn send_to_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    workout: u16,
    serial: &str,
) -> Result<(), String> {
    connect::send_to_connect(&pool, &settings, &connect, workout, serial).await
}
