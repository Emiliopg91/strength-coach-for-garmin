use std::collections::HashMap;

use rusqlite_orm::database::DatabasePool;
use strength_coach_for_garmin_macros::traced_command;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_log::log::{error, info};

use crate::{
    ConnectHandle, MtpLock, SettingsLock, constants,
    dto::app::{AppEnvironment, Settings},
    logic::{
        app::{
            self,
            helpers::{backup, profiles},
        },
        prompts::helpers::requests::Prompts,
        settings_language,
        ui::{ask_open_path, ask_save_path, event_sink, show_main_window},
    },
    utils::translations::translate,
};

/// Current in-memory settings (units, language and startup behaviour).
#[traced_command]
#[tauri::command]
pub async fn get_settings(settings: State<'_, SettingsLock>) -> Result<Settings, String> {
    app::get_settings(&settings).await
}

/// Signals that the main window has mounted. Shows it and, in the background: installs the udev rules if missing (exits the app if that fails), syncs the
/// Connect devices, starts the USB device watcher, imports from Connect if enabled in
/// the settings (behind the loading overlay), sends pending workouts to Connect, geocodes pending activities and checks for updates.
#[traced_command]
#[tauri::command]
pub async fn notify_frontend_ready(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    prompts: State<'_, Prompts>,
) -> Result<(), String> {
    info!("UI ready");
    let events = event_sink(&app);

    {
        let app = app.clone();
        let (pool, settings, connect, mtp, prompts, events) = (
            pool.inner().clone(),
            settings.inner().clone(),
            connect.inner().clone(),
            mtp.inner().clone(),
            prompts.inner().clone(),
            events.clone(),
        );
        tauri::async_runtime::spawn(async move {
            if let Err(e) =
                app::startup_sync(&pool, &settings, &connect, &mtp, &prompts, &events).await
            {
                error!("Error installing udev rules: {e}");
                app.exit(constants::ExitCodes::UdevError.into());
            }
        });
    }

    let _ = show_main_window(&app);

    app::start_background_tasks(&pool, &settings, &connect, &mtp, &events);
    Ok(())
}

/// Whether this is a debug build, a release one or a release one running from an AppImage.
#[traced_command]
#[tauri::command]
pub async fn get_environment() -> AppEnvironment {
    app::get_environment().await
}

/// Stores the setting `name` (a `settings_keys` constant) as `value`, given as text (`"true"` /
/// `"false"` for flags, the enum name for units, language and gender, `YYYY-MM-DD` or empty for
/// the birth date, centimeters or empty for the height), and applies its side effect:
/// autostart for `START_ON_BOOT`. Notifies on success. On failure, shows a persistent error
/// notification and rejects with the message.
#[traced_command]
#[tauri::command]
pub async fn update_settings_value(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    name: &str,
    value: &str,
) -> Result<(), String> {
    let set_autostart = |enable: bool| {
        if enable {
            app.autolaunch().enable()
        } else {
            app.autolaunch().disable()
        }
        .map_err(|e| e.to_string())
    };
    app::update_settings_value(&pool, &settings, name, value, set_autostart).await
}

/// Every translation key resolved to the current language, to bootstrap the frontend i18n.
#[traced_command(log_payload = false)]
#[tauri::command]
pub async fn get_translations(
    settings: State<'_, SettingsLock>,
) -> Result<HashMap<String, String>, String> {
    app::get_translations(&settings).await
}

/// Name of the profile the app runs on.
#[traced_command]
#[tauri::command]
pub async fn get_profile_name() -> String {
    constants::PROFILE_NAME.clone()
}

/// Names of the existing profiles, sorted.
#[traced_command]
#[tauri::command]
pub async fn get_profiles() -> Result<Vec<String>, String> {
    profiles::get_profiles().await
}

/// Creates the empty profile `name`, without switching to it.
#[traced_command]
#[tauri::command]
pub async fn create_profile(settings: State<'_, SettingsLock>, name: &str) -> Result<(), String> {
    profiles::create_profile(&settings, name).await
}

/// Restarts the app on the existing profile `name`. Only returns on an error found before leaving
/// the current one.
#[traced_command]
#[tauri::command]
pub async fn switch_profile(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    mtp: State<'_, MtpLock>,
    name: &str,
) -> Result<(), String> {
    profiles::switch_profile(&pool, &settings, &mtp, name).await
}

/// Renames the current profile to `name`, moving its data and Connect credentials, and restarts
/// the app on it. Only returns on an error that left the current profile untouched.
#[traced_command]
#[tauri::command]
pub async fn rename_profile(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    name: &str,
) -> Result<(), String> {
    profiles::rename_profile(&pool, &settings, &connect, &mtp, name).await
}

/// Asks where to save a backup of the current profile (defaulting to the home dir) and writes it
/// there, notifying the path. Resolves without doing anything if the dialog is cancelled. On
/// failure, shows a persistent error notification and rejects with the message.
#[traced_command]
#[tauri::command]
pub async fn backup_profile(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<(), String> {
    let default_file = backup::default_backup_file(&settings);
    let title = translate("select_file_save_backup", settings_language(&settings));
    let ext = backup::BACKUP_EXTENSION;
    let Some(file) = ask_save_path(&app, &default_file, "SQLite", ext, &title).await? else {
        return Ok(());
    };
    backup::backup_profile(&pool, &settings, file).await
}

/// Asks for a backup and replaces the data of the current profile with it, restarting the app.
/// Resolves without doing anything if the dialog is cancelled; otherwise only returns on an error
/// that left the current data untouched, after showing a persistent error notification.
#[traced_command]
#[tauri::command]
pub async fn restore_profile(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    mtp: State<'_, MtpLock>,
) -> Result<(), String> {
    let title = translate("select_file_open_backup", settings_language(&settings));
    let ext = backup::BACKUP_EXTENSION;
    let Some(file) = ask_open_path(&app, "SQLite", ext, &title).await? else {
        return Ok(());
    };
    backup::restore_profile(&pool, &settings, &mtp, file).await
}
