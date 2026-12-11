use std::{env, os::unix::process::CommandExt, process::Command};

use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info, warn};
use tokio::fs;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    logic::settings_language,
    utils::{
        constants::{self, ExitCodes},
        translations::{translate, translate_and_replace},
    },
};

/// Names of the existing profiles, sorted. Only folders with a valid name count: any other can't be
/// started.
pub async fn get_profiles() -> Result<Vec<String>, String> {
    let mut read_dir = fs::read_dir(&*constants::PROFILES_DIR)
        .await
        .map_err(|e| e.to_string())?;

    let mut profiles = Vec::new();
    while let Some(entry) = read_dir.next_entry().await.map_err(|e| e.to_string())? {
        let is_dir = entry.file_type().await.is_ok_and(|t| t.is_dir());
        let name = entry.file_name().to_string_lossy().to_string();
        if is_dir && constants::is_valid_profile_name(&name) {
            profiles.push(name);
        }
    }
    profiles.sort();

    Ok(profiles)
}

/// Creates the empty profile `name`, to switch to it later: its database and the rest of its data
/// are created the first time the app starts on it. Errors come translated, to be shown as is.
pub async fn create_profile(settings: &SettingsLock, name: &str) -> Result<(), String> {
    let lang = settings_language(settings);

    if !constants::is_valid_profile_name(name) {
        return Err(translate("profile_name_invalid", lang));
    }

    let dir = constants::PROFILES_DIR.join(name);
    if fs::try_exists(&dir).await.map_err(|e| e.to_string())? {
        return Err(translate_and_replace(
            "profile_already_exists",
            &[name],
            lang,
        ));
    }

    fs::create_dir(&dir).await.map_err(|e| e.to_string())?;
    info!("Created profile '{name}'");

    Ok(())
}

/// Restarts the app on the existing profile `name`. Only returns on an error found before closing
/// the database, translated to be shown as is.
pub async fn switch_profile(
    pool: &DatabasePool,
    settings: &SettingsLock,
    mtp: &MtpLock,
    name: &str,
) -> Result<(), String> {
    if name == constants::PROFILE_NAME.as_str() {
        return Ok(());
    }

    let lang = settings_language(settings);
    let exists = constants::is_valid_profile_name(name)
        && fs::try_exists(constants::PROFILES_DIR.join(name))
            .await
            .map_err(|e| e.to_string())?;
    if !exists {
        return Err(translate_and_replace("profile_not_found", &[name], lang));
    }

    info!("Waiting for device operations to finish...");
    let _mtp = mtp.lock().await;

    info!("Closing database...");
    pool.close().await;

    if let Err(e) = fs::write(&*constants::LATEST_PROFILE_PATH, name).await {
        warn!("Could not save latest profile: {e}");
    }

    restart(name)
}

/// Renames the current profile to `new_name` and restarts the app on it.
///
/// Up to closing the database every step can be undone in place, so a failure returns an error and
/// the app goes on with the current profile. From then on the database can't be reopened, so the
/// app always restarts: on `new_name` if the profile directory was moved, otherwise on the current
/// profile, after moving the Connect credentials back. Errors come translated, to be shown as is.
pub async fn rename_profile(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    new_name: &str,
) -> Result<(), String> {
    let current = constants::PROFILE_NAME.as_str();
    let lang = settings_language(settings);

    if !constants::is_valid_profile_name(new_name) {
        return Err(translate("profile_name_invalid", lang));
    }
    let new_dir = constants::PROFILES_DIR.join(new_name);
    if fs::try_exists(&new_dir).await.map_err(|e| e.to_string())? {
        return Err(translate_and_replace(
            "profile_already_exists",
            &[new_name],
            lang,
        ));
    }

    // A device sync writes the database and the pending folder: wait for it, and keep any new one
    // from starting until the restart
    info!("Waiting for device operations to finish...");
    let _mtp = mtp.lock().await;

    info!("Moving Connect credentials...");
    let auth = connect
        .move_keyring_profile(current, new_name)
        .await
        .map_err(|e| translate_and_replace("profile_credentials_error", &[&e.to_string()], lang))?;

    info!("Closing database...");
    pool.close().await;

    info!("Moving profile directory...");
    if let Err(e) = fs::rename(&*constants::PROFILE_DIR, &new_dir).await {
        error!("Could not move the profile directory, rolling back: {e}");
        // Moving them back takes the lock again; the new one is held until the restart as well
        drop(auth);
        let _auth = connect
            .move_keyring_profile(new_name, current)
            .await
            .inspect_err(|e| {
                error!("Could not move the Connect credentials back, login required: {e}")
            });
        restart(current);
    }

    // Only read if the app is started again without the profile variable, e.g. if the restart fails
    if let Err(e) = fs::write(&*constants::LATEST_PROFILE_PATH, new_name).await {
        warn!("Could not save latest profile: {e}");
    }

    restart(new_name)
}

/// Replaces this process with a new instance of the app on `profile`, with the same arguments.
/// Exits if that fails: the database is closed by then.
fn restart(profile: &str) -> ! {
    info!("Restarting application on profile '{profile}'...");
    let err = match env::current_exe() {
        Ok(exe) => {
            let mut args = env::args_os();
            let mut cmd = Command::new(exe);
            if let Some(arg0) = args.next() {
                cmd.arg0(arg0);
            }
            cmd.args(args)
                .env(constants::PROFILE_ENV_VAR, profile)
                .exec()
        }
        Err(e) => e,
    };

    error!("Could not restart the application: {err}");
    std::process::exit(ExitCodes::RestartError.into())
}
