pub mod commands;

use rusqlite_orm::database::DatabasePool;

use crate::{
    SettingsLock,
    dao::user::{UserData, UserKey, parse_birth_date, parse_height},
    logic::settings::{Key, update_settings},
    utils::events::{BackendEvent, EventSink},
};

/// Updates the value `key` of the data of the user: persists it to the DB and refreshes the
/// in-memory settings.
pub async fn update_user_value(
    pool: &DatabasePool,
    settings: &SettingsLock,
    key: UserKey,
    value: &str,
) -> Result<(), String> {
    update_settings(pool, settings, Key::User(key), |updated| {
        match key {
            UserKey::Gender => updated.gender = Some(value.try_into()?),
            UserKey::BirthDate => updated.birth_date = parse_birth_date(value)?,
            UserKey::Height => updated.height = parse_height(value)?,
        }
        Ok(())
    })
    .await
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
