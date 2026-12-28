use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, State};

use crate::{ConnectHandle, MtpLock, SettingsLock, dto::devices::DeviceListItem, logic::garmin};

/// Email of the user logged into Connect, `null` if none.
#[tauri_rs_ts_ipc::command]
pub async fn connect_logged_user(
    connect: State<'_, ConnectHandle>,
) -> Result<Option<String>, String> {
    garmin::connect_logged_user(&connect).await
}

/// Asks for the Connect credentials (and MFA code, if required) through the frontend prompts until
/// the login succeeds or the user cancels. On success, syncs the Connect devices and sends them the
/// pending workouts. Resolves to the logged user, `null` if cancelled.
#[tauri_rs_ts_ipc::command]
pub async fn connect_login(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Option<String>, String> {
    garmin::connect_login(&pool, &settings, &connect, &app).await
}

/// Logs out of Connect, discarding the stored session.
#[tauri_rs_ts_ipc::command]
pub async fn connect_logout(connect: State<'_, ConnectHandle>) -> Result<(), String> {
    garmin::connect_logout(&connect).await
}

/// Every registered device, leaving out the Connect pseudo-device.
#[tauri_rs_ts_ipc::command]
pub async fn get_registered_devices(
    pool: State<'_, DatabasePool>,
) -> Result<Vec<DeviceListItem>, String> {
    garmin::get_registered_devices(&pool).await
}

/// Renames the device `serial`; a blank `name` gives it back its model. Resolves to the stored
/// name. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_device_name(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    serial: &str,
    name: &str,
) -> Result<String, String> {
    garmin::set_device_name(&pool, &settings, serial, name).await
}

/// Downloads and imports the Connect activities of the last 15 days not stored yet. Files that fail
/// to parse are kept as pending; new activities are geocoded in the background. Resolves to the
/// number of activities imported. On failure, shows a persistent error notification and rejects with
/// the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_from_connect(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
) -> Result<usize, String> {
    garmin::import_from_connect(&pool, &settings, &connect, &mtp, &app).await
}

/// Imports the Connect weight entries logged since the newest stored entry, skipping dates
/// already stored. Notifies how many were added, if any, and resolves to that number. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_weight_from_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<usize, String> {
    garmin::import_weight_from_connect(&pool, &settings, &connect).await
}

/// Downloads the daily health metrics from Connect: those of the days not stored yet, of the
/// days that weren't over when downloaded and of the last week again. Resolves to the number of days stored. On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_health_from_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<usize, String> {
    garmin::import_health_from_connect(&pool, &settings, &connect).await
}

/// Downloads the daily nutrition from Connect, apart from the health metrics: that of the days not
/// stored yet, of the days that weren't over when downloaded and of the last week again. Resolves to
/// the number of days stored. On failure, shows a persistent error notification and rejects with the
/// message.
#[tauri_rs_ts_ipc::command]
pub async fn import_nutrition_from_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<usize, String> {
    garmin::import_nutrition_from_connect(&pool, &settings, &connect).await
}

/// Downloads over USB the activities recorded by the device `serial` since its last sync and
/// imports them, moving the sync mark. Files that fail to parse are kept as pending; new activities
/// are geocoded in the background. Resolves to the number of activities imported. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_from_device(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    serial: &str,
) -> Result<usize, String> {
    garmin::import_from_device(&pool, &settings, &connect, &mtp, &app, serial).await
}

/// Queues `workout` in Connect for delivery to the device `serial`, uploading it first if Connect
/// doesn't have it yet, and registers the pair so later changes are re-sent. Notifies on success.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn send_to_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    workout: u16,
    serial: &str,
) -> Result<(), String> {
    garmin::send_to_connect(&pool, &settings, &connect, workout, serial).await
}

/// Sends `workout` over USB to the device `serial` if it's connected; otherwise queues it to be
/// sent the next time it's plugged in. Either way the pair is registered so later changes are
/// re-sent, and the outcome is notified. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn send_to_device(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    mtp: State<'_, MtpLock>,
    workout: u16,
    serial: &str,
) -> Result<(), String> {
    garmin::send_to_device(&pool, &settings, &mtp, workout, serial).await
}
