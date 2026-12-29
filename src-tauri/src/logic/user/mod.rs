pub mod commands;

use rusqlite_orm::database::DatabasePool;

use crate::{
    SettingsLock,
    dao::user::{User, UserKey, parse_birth_date, parse_height},
    dto::{
        app::Settings,
        notifications::{NotificationDefinition, NotificationKind},
        user::UserData,
    },
    logic::{report_error, settings_language},
    utils::{
        notifications::show_notification,
        translations::{Languages, translate},
    },
};

/// Returns the data of the user of the profile.
pub async fn get_user(pool: &DatabasePool) -> UserData {
    User::get(pool).await
}

/// Returns the current in-memory settings.
pub async fn get_settings(settings: &SettingsLock) -> Settings {
    settings.read().unwrap().clone()
}

/// Persists `value` as the value `key` of the data of the user or their settings, notifying how it
/// went.
pub async fn update_user_value(
    pool: &DatabasePool,
    settings: &SettingsLock,
    key: UserKey,
    value: &str,
) -> Result<(), String> {
    update_user_values(pool, settings, &[(key, value)]).await
}

/// Persists each value of the data of the user or their settings, all or none, refreshes the
/// in-memory settings and notifies how it went once. Values are given as text, as
/// [`update_user_value`] takes them.
pub async fn update_user_values(
    pool: &DatabasePool,
    settings: &SettingsLock,
    values: &[(UserKey, &str)],
) -> Result<(), String> {
    let res: Result<(), String> = async {
        let mut stored = Vec::with_capacity(values.len());
        let mut updated = settings.read().unwrap().clone();
        let mut settings_changed = false;
        for &(key, value) in values {
            let mut data = UserData::default();
            match key {
                UserKey::Gender => data.gender = Some(value.parse()?),
                UserKey::BirthDate => data.birth_date = parse_birth_date(value)?,
                UserKey::DailyActivity => data.daily_activity = value.parse()?,
                UserKey::Height => data.height = parse_height(value)?,
                UserKey::WeightGoal => data.weight_goal = value.parse()?,
                UserKey::DistanceUnit => updated.distance_unit = value.parse()?,
                UserKey::WeightUnit => updated.weight_unit = value.parse()?,
                UserKey::Language => updated.language = Languages::from_name(value),
                UserKey::SyncOnStart => updated.sync_on_start = value == "true",
                UserKey::AutoSync => updated.auto_sync = value == "true",
            }
            let setting = updated.value(key);
            settings_changed |= setting.is_some();
            stored.push((key, setting.or(data.value(key)).unwrap_or_default()));
        }
        pool.run_in_transaction(async move |tx| {
            for (key, value) in stored {
                User::set(tx, key, value).await?;
            }
            Ok(())
        })
        .await
        .map_err(|e| e.to_string())?;

        if settings_changed {
            *settings.write().unwrap() = updated;
        }
        Ok(())
    }
    .await;

    match res {
        Ok(()) => {
            show_notification(NotificationDefinition {
                title: translate("ok_update_settings", settings_language(settings)),
                body: String::new(),
                kind: NotificationKind::Temporal,
            });
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_update_settings",
            "Error updating the user data",
        )),
    }
}
