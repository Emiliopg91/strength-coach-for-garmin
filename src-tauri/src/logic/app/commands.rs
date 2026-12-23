use std::sync::atomic::Ordering;

use std::collections::HashMap;

use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, State};
use tauri_plugin_log::log::{error, info};

use crate::{
    ConnectHandle, FirstRun, MtpLock, SettingsLock, constants,
    dto::app::{AppEnvironment, HelpPage},
    logic::{
        app::{
            self,
            helpers::{backup, profiles},
        },
        prompts::helpers::requests::Prompts,
        settings_language,
    },
    utils::translations::translate,
    utils::ui::{ask_open_path, ask_save_path, show_help, show_main_window},
};

/// Signals that the main window has mounted. Shows it and, in the background: installs the udev rules if missing (exits the app if that fails), syncs the
/// Connect devices, starts the USB device watcher, imports from Connect if enabled in
/// the settings (behind the loading overlay), sends pending workouts to Connect, geocodes pending activities and checks for updates.
#[tauri_rs_ts_ipc::command]
pub async fn notify_frontend_ready(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    prompts: State<'_, Prompts>,
) -> Result<(), String> {
    info!("UI ready");

    {
        let app = app.clone();
        let (pool, settings, connect, mtp, prompts, app) = (
            pool.inner().clone(),
            settings.inner().clone(),
            connect.inner().clone(),
            mtp.inner().clone(),
            prompts.inner().clone(),
            app.clone(),
        );
        tauri::async_runtime::spawn(async move {
            if let Err(e) =
                app::startup_sync(&pool, &settings, &connect, &mtp, &prompts, &app).await
            {
                error!("Error installing udev rules: {e}");
                app.exit(constants::ExitCodes::UdevError.into());
            }
        });
    }

    let _ = show_main_window(&app);

    app::start_background_tasks(&pool, &settings, &connect, &mtp, &app);
    Ok(())
}

/// Whether this is a debug build, a release one or a release one running from an AppImage.
#[tauri_rs_ts_ipc::command]
pub async fn get_environment() -> AppEnvironment {
    app::get_environment().await
}

/// Shows `page` of the online wiki in the help window, opening it if it isn't yet.
#[tauri_rs_ts_ipc::command]
pub async fn open_help(
    app: AppHandle,
    settings: State<'_, SettingsLock>,
    page: HelpPage,
) -> Result<(), String> {
    let title = translate("help", settings_language(&settings));
    show_help(&app, page, &format!("{title} - {}", *constants::APP_NAME)).map_err(|e| e.to_string())
}

/// Every translation key resolved to the current language, to bootstrap the frontend i18n.
#[tauri_rs_ts_ipc::command(log_payload = false)]
pub async fn get_translations(
    settings: State<'_, SettingsLock>,
) -> Result<HashMap<String, String>, String> {
    app::get_translations(&settings).await
}

/// Name of the profile the app runs on.
#[tauri_rs_ts_ipc::command]
pub async fn get_profile_name() -> String {
    constants::PROFILE_NAME.clone()
}

/// Names of the existing profiles, sorted.
#[tauri_rs_ts_ipc::command]
pub async fn get_profiles() -> Result<Vec<String>, String> {
    profiles::get_profiles().await
}

/// Creates the empty profile `name`, without switching to it.
#[tauri_rs_ts_ipc::command]
pub async fn create_profile(settings: State<'_, SettingsLock>, name: &str) -> Result<(), String> {
    profiles::create_profile(&settings, name).await
}

/// Whether this is the first start of the profile. Only true once, so a reload of the window
/// doesn't count as another.
#[tauri_rs_ts_ipc::command]
pub fn take_first_run(first_run: State<'_, FirstRun>) -> bool {
    first_run.swap(false, Ordering::Relaxed)
}

/// Restarts the app on the existing profile `name`. Only returns on an error found before leaving
/// the current one.
#[tauri_rs_ts_ipc::command]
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
#[tauri_rs_ts_ipc::command]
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
#[tauri_rs_ts_ipc::command]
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
#[tauri_rs_ts_ipc::command]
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
