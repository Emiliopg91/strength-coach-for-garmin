pub mod commands;

use rusqlite_orm::database::DatabasePool;

use crate::{
    SettingsLock,
    dao::settings::SettingKey,
    dto::{
        app::Settings,
        notifications::{NotificationDefinition, NotificationKind},
    },
    logic::report_error,
    utils::notifications::show_notification,
    utils::translations::{Languages, translate},
};

/// Returns the current in-memory app settings.
pub async fn get_settings(settings: &SettingsLock) -> Result<Settings, String> {
    Ok(settings.read().unwrap().clone())
}

/// Updates the setting `key`: applies its side effect (`set_autostart` with the new flag for
/// `StartOnBoot`), persists it to the DB and refreshes the in-memory settings.
pub async fn update_settings_value(
    pool: &DatabasePool,
    settings: &SettingsLock,
    key: SettingKey,
    value: &str,
    set_autostart: impl FnOnce(bool) -> Result<(), String>,
) -> Result<(), String> {
    update_settings(pool, settings, key, |updated| {
        let flag = value == "true";
        match key {
            SettingKey::DistanceUnit => updated.distance_unit = value.try_into()?,
            SettingKey::WeightUnit => updated.weight_unit = value.try_into()?,
            SettingKey::Language => updated.language = Languages::from_name(value),
            SettingKey::StartOnBoot => {
                // Before saving, so a failure leaves the setting as it was
                set_autostart(flag)?;
                updated.start_boot = flag;
            }
            SettingKey::SyncOnStart => updated.sync_on_start = flag,
            SettingKey::AiProvider => {
                updated.ai_provider = match value {
                    "" => None,
                    value => Some(value.try_into()?),
                };
                // The model is kept: one the provider doesn't offer stands for its default one
            }
            SettingKey::AiModel => updated.ai_model = value.to_string(),
            SettingKey::AiEffort => updated.ai_effort = value.try_into()?,
            SettingKey::Version => return Err("The version can't be set".to_string()),
        }
        Ok(())
    })
    .await
}

/// Persists `key` as `change` leaves it and takes the settings as the loaded ones, notifying how
/// it went.
async fn update_settings(
    pool: &DatabasePool,
    settings: &SettingsLock,
    key: SettingKey,
    change: impl FnOnce(&mut Settings) -> Result<(), String>,
) -> Result<(), String> {
    let res: Result<Languages, String> = async {
        let mut updated = settings.read().unwrap().clone();
        change(&mut updated)?;
        updated
            .save_setting(pool, key)
            .await
            .map_err(|e| e.to_string())?;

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
