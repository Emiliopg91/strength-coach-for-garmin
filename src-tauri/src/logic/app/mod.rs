use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;
pub mod commands;
pub mod helpers;

use std::collections::HashMap;

use rusqlite_orm::database::DatabasePool;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dto::app::AppEnvironment,
    logic::{
        activities::helpers::geolocation::spawn_geolocation_update,
        app::helpers::updates::check_for_update,
        garmin::{
            helpers::{
                connect::pending::up_to_date_connect, devices::get_devices_from_connect,
                mtp::watcher::start_device_watcher,
            },
            import_on_start, imports_on_start, keep_refreshed,
        },
        prompts::helpers::requests::Prompts,
        settings_language,
    },
    utils::events::{FinishLoading, StartLoading},
    utils::translations::{TRANSLATIONS, translate},
};
#[cfg(target_os = "linux")]
use crate::{logic::app::helpers::udev::install_udev_rules, udev::UdevManager};

/// Startup work that needs the frontend: installs the udev rules if missing or outdated (the
/// password dialog lives in the frontend) and starts the USB device watcher. Fails only if the udev
/// rules could not be installed.
pub async fn startup_sync<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    prompts: &Prompts,
    app: &AppHandle<R>,
) -> Result<(), String> {
    // Windows gives access to the devices without any setup
    #[cfg(target_os = "linux")]
    if !UdevManager::rules_up_to_date() {
        install_udev_rules(prompts, app).await?;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = prompts;

    start_device_watcher(pool, settings, connect, mtp, app);
    Ok(())
}

/// Syncs the Connect devices, imports from Connect if enabled and retries the pending uploads, in
/// the background. The uploads are retried again every time Connect is back after an outage, and the
/// data refreshed every few minutes if enabled.
/// With an import, the loading overlay is requested before returning: the frontend is still showing
/// its own for the startup, so it stays until the import ends.
fn start_connect_sync<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
) {
    let import = imports_on_start(settings, connect);
    if import {
        let _ = StartLoading.emit(app);
    }

    let (pool, settings, connect, mtp, app) = (
        pool.clone(),
        settings.clone(),
        connect.clone(),
        mtp.clone(),
        app.clone(),
    );
    tauri::async_runtime::spawn(async move {
        if import {
            import_on_start(&pool, &settings, &connect, &mtp, &app).await;
            let _ = FinishLoading.emit(&app);
        } else {
            get_devices_from_connect(&pool, &connect, &app).await;
        }
        // In the same task, so two rounds never upload the same at once
        let uploads = async {
            loop {
                up_to_date_connect(&pool, &settings, &connect).await;
                connect.recovered().await;
            }
        };
        futures_util::join!(
            uploads,
            keep_refreshed(&pool, &settings, &connect, &mtp, &app)
        );
    });
}

/// Starts the rest of the startup work in the background: the Connect sync, geocoding the pending
/// activities and the hourly update check.
pub fn start_background_tasks<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
) {
    start_connect_sync(pool, settings, connect, mtp, app);
    spawn_geolocation_update(pool, connect, app);

    let settings = settings.clone();
    tauri::async_runtime::spawn(async move { check_for_update(&settings).await });
}

/// Reports whether this is a debug build, a release one or a release one running from an AppImage.
pub async fn get_environment() -> AppEnvironment {
    if cfg!(debug_assertions) {
        return AppEnvironment::Debug;
    }
    #[cfg(target_os = "linux")]
    if crate::utils::appimage::APPDIR.is_some() {
        return AppEnvironment::AppImage;
    }
    AppEnvironment::Release
}

/// Returns every translation key resolved to the current UI language, for the frontend's i18n bootstrap.
pub async fn get_translations(settings: &SettingsLock) -> Result<HashMap<String, String>, String> {
    let lang = settings_language(settings);
    Ok(TRANSLATIONS
        .keys()
        .map(|k| (k.to_string(), translate(k, lang)))
        .collect())
}
