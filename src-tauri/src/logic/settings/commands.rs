use rusqlite_orm::database::DatabasePool;
use strength_coach_for_garmin_macros::traced_command;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use crate::{SettingsLock, dao::settings::SettingKey, dto::app::Settings, logic::settings};

/// Current in-memory settings (units, language and startup behaviour).
#[traced_command]
#[tauri::command]
pub async fn get_settings(settings: State<'_, SettingsLock>) -> Result<Settings, String> {
    settings::get_settings(&settings).await
}

/// Stores the setting `key` as `value`, given as text (`"true"` / `"false"` for flags, the enum
/// name for units and language), and applies its side effect: autostart for `StartOnBoot`.
/// Notifies on success. On failure, shows a persistent error notification and rejects with the
/// message.
#[traced_command]
#[tauri::command]
pub async fn update_settings_value(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    key: SettingKey,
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
    settings::update_settings_value(&pool, &settings, key, value, set_autostart).await
}
