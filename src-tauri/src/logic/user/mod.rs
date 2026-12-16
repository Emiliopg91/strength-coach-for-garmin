pub mod commands;

use rusqlite_orm::database::DatabasePool;

use crate::{
    SettingsLock,
    dao::user::{User, UserKey, parse_birth_date, parse_height, parse_target_weight},
    dto::{
        notifications::{NotificationDefinition, NotificationKind},
        user::UserData,
    },
    logic::{report_error, settings_language},
    utils::{notifications::show_notification, translations::translate},
};

/// Returns the data of the user of the profile.
pub async fn get_user(pool: &DatabasePool) -> UserData {
    User::get(pool).await
}

/// Persists `value` as the value `key` of the data of the user, notifying how it went.
pub async fn update_user_value(
    pool: &DatabasePool,
    settings: &SettingsLock,
    key: UserKey,
    value: &str,
) -> Result<(), String> {
    let res: Result<(), String> = async {
        let mut data = UserData::default();
        match key {
            UserKey::Gender => data.gender = Some(value.try_into()?),
            UserKey::BirthDate => data.birth_date = parse_birth_date(value)?,
            UserKey::DailyActivity => data.daily_activity = value.try_into()?,
            UserKey::Height => data.height = parse_height(value)?,
            UserKey::TargetWeight => data.target_weight = parse_target_weight(value)?,
        }
        let value = data.value(key).unwrap_or_default();
        pool.run_in_transaction(async move |tx| Ok(User::set(tx, key, value).await?))
            .await
            .map_err(|e| e.to_string())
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
