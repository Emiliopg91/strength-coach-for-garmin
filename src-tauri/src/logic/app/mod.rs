pub mod commands;
pub mod helpers;

use std::collections::HashMap;

use rusqlite_orm::database::DatabasePool;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::settings::{
        UserData, parse_birth_date, parse_height,
        settings_keys::{
            BIRTH_DATE, DISTANCE_UNIT, GENDER, HEIGHT, LANGUAGE, START_ON_BOOT, SYNC_ON_START,
            WEIGHT_UNIT,
        },
    },
    dto::{
        app::{AppEnvironment, Settings},
        notifications::{NotificationDefinition, NotificationKind},
    },
    logic::{
        activities::helpers::geolocation::spawn_geolocation_update,
        app::helpers::updates::check_for_update,
        events::{BackendEvent, EventSink},
        garmin::{
            helpers::{
                connect::pending::up_to_date_connect, devices::get_devices_from_connect,
                mtp::watcher::start_device_watcher,
            },
            import_on_start, imports_on_start,
        },
        notifications::show_notification,
        prompts::helpers::requests::Prompts,
        report_error, settings_language,
    },
    utils::translations::{Languages, TRANSLATIONS, translate},
};
#[cfg(target_os = "linux")]
use crate::{logic::app::helpers::udev::install_udev_rules, udev::UdevManager};

/// Returns the current in-memory app settings.
pub async fn get_settings(settings: &SettingsLock) -> Result<Settings, String> {
    Ok(settings.read().unwrap().clone())
}

/// Startup work that needs the frontend: installs the udev rules if missing or outdated (the
/// password dialog lives in the frontend) and starts the USB device watcher. Fails only if the udev
/// rules could not be installed.
pub async fn startup_sync(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    prompts: &Prompts,
    events: &EventSink,
) -> Result<(), String> {
    // Windows gives access to the devices without any setup
    #[cfg(target_os = "linux")]
    if !UdevManager::rules_up_to_date() {
        install_udev_rules(prompts, events).await?;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = prompts;

    start_device_watcher(pool, settings, connect, mtp, events);
    Ok(())
}

/// Syncs the Connect devices, imports from Connect if enabled and retries the pending uploads, in
/// the background. The uploads are retried again every time Connect is back after an outage.
/// With an import, the loading overlay is requested before returning: the frontend is still showing
/// its own for the startup, so it stays until the import ends.
fn start_connect_sync(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    events: &EventSink,
) {
    let import = imports_on_start(settings, connect);
    if import {
        events.emit(BackendEvent::StartLoading);
    }

    let (pool, settings, connect, mtp, events) = (
        pool.clone(),
        settings.clone(),
        connect.clone(),
        mtp.clone(),
        events.clone(),
    );
    tauri::async_runtime::spawn(async move {
        if import {
            import_on_start(&pool, &settings, &connect, &mtp, &events).await;
            events.emit(BackendEvent::FinishLoading);
        } else {
            get_devices_from_connect(&pool, &connect, &events).await;
        }
        // In the same task, so two rounds never upload the same at once
        loop {
            up_to_date_connect(&pool, &settings, &connect).await;
            connect.recovered().await;
        }
    });
}

/// Starts the rest of the startup work in the background: the Connect sync, geocoding the pending
/// activities and the hourly update check.
pub fn start_background_tasks(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    events: &EventSink,
) {
    start_connect_sync(pool, settings, connect, mtp, events);
    spawn_geolocation_update(pool, connect, events);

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

/// Updates a single named setting: persists it to the DB, applies its side effect (`set_autostart`
/// with the new flag for `START_ON_BOOT`) and refreshes the in-memory settings.
pub async fn update_settings_value(
    pool: &DatabasePool,
    settings: &SettingsLock,
    name: &str,
    value: &str,
    set_autostart: impl FnOnce(bool) -> Result<(), String>,
) -> Result<(), String> {
    let name = name.to_string();
    let value = value.to_string();

    let res: Result<Languages, String> = async {
        let flag = value == "true";
        let mut updated = settings.read().unwrap().clone();
        match name.as_str() {
            DISTANCE_UNIT => updated.distance_unit = value.as_str().try_into()?,
            WEIGHT_UNIT => updated.weight_unit = value.as_str().try_into()?,
            GENDER => updated.gender = Some(value.as_str().try_into()?),
            BIRTH_DATE => updated.birth_date = parse_birth_date(&value)?,
            HEIGHT => updated.height = parse_height(&value)?,
            LANGUAGE => updated.language = Languages::from_name(&value),
            START_ON_BOOT => updated.start_boot = flag,
            SYNC_ON_START => updated.sync_on_start = flag,
            _ => unreachable!(),
        }

        // Before saving, so a failure leaves the setting as it was
        if name == START_ON_BOOT {
            set_autostart(flag)?;
        }
        updated.save(pool).await.map_err(|e| e.to_string())?;

        let lang = updated.language;
        *settings.write().unwrap() = updated;
        Ok(lang)
    }
    .await;

    match res {
        Ok(lang) => {
            show_notification(NotificationDefinition {
                title: translate("ok_update_settings", lang),
                body: String::new(),
                kind: NotificationKind::Temporal,
            });
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_update_settings",
            "Error updating settings",
        )),
    }
}

/// Returns every translation key resolved to the current UI language, for the frontend's i18n bootstrap.
pub async fn get_translations(settings: &SettingsLock) -> Result<HashMap<String, String>, String> {
    let lang = settings_language(settings);
    Ok(TRANSLATIONS
        .keys()
        .map(|k| (k.to_string(), translate(k, lang)))
        .collect())
}

/// Takes into the loaded settings what was stored of the profile from the activities or Connect,
/// as the user hadn't set it, and lets the frontend know.
pub(crate) fn take_filled_user_data(settings: &SettingsLock, events: &EventSink, data: UserData) {
    let updated = {
        let mut settings = settings.write().unwrap();
        settings.gender = settings.gender.or(data.gender);
        settings.height = settings.height.or(data.height);
        settings.birth_date = settings.birth_date.take().or(data.birth_date);
        settings.clone()
    };
    events.emit(BackendEvent::SettingsChanged(updated));
}
