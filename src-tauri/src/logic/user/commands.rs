use rusqlite_orm::database::DatabasePool;
use strength_coach_for_garmin_macros::traced_command;
use tauri::State;

use crate::{SettingsLock, dao::user::UserKey, dto::user::UserData, logic::user};

/// Gender, birth date and height of the user of the profile, each `null` if not given.
#[traced_command]
#[tauri::command]
pub async fn get_user(pool: State<'_, DatabasePool>) -> Result<UserData, String> {
    Ok(user::get_user(&pool).await)
}

/// Stores the value `key` of the data of the user as `value`, given as text (the enum name for
/// the gender, `YYYY-MM-DD` or empty for the birth date, centimeters or empty for the height).
/// Notifies on success. On failure, shows a persistent error notification and rejects with the
/// message.
#[traced_command]
#[tauri::command]
pub async fn update_user_value(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    key: UserKey,
    value: &str,
) -> Result<(), String> {
    user::update_user_value(&pool, &settings, key, value).await
}
