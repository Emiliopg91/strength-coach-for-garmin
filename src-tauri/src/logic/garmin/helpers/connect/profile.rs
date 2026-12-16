use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, warn};

use crate::{
    ConnectHandle, SettingsLock,
    dao::settings::Settings,
    logic::{app::take_filled_user_data, events::EventSink},
};

/// Whether the profile lacks some of what Connect can tell of the user.
pub(crate) fn lacks_user_data(settings: &SettingsLock) -> bool {
    let settings = settings.read().unwrap();
    settings.gender.is_none() || settings.height.is_none() || settings.birth_date.is_none()
}

/// Fills the gender, height and birth date the user hasn't set with those of their Connect
/// profile, without asking Connect if they set them all. Meant to run after what the user waits
/// for, as the request can be slow. Not worth telling the user about, so a failure is only logged.
pub(in crate::logic::garmin) async fn fill_user_data_from_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    events: &EventSink,
) {
    if !lacks_user_data(settings) {
        return;
    }
    let data = match connect.user_data().await {
        Ok(data) if !data.is_empty() => data,
        Ok(_) => return,
        Err(e) => {
            warn!("Could not get the user data from Connect: {e}");
            return;
        }
    };
    match pool
        .run_in_transaction(async move |tx| Ok(Settings::fill_user_data(tx, &data).await?))
        .await
    {
        Ok(filled) if !filled.is_empty() => take_filled_user_data(settings, events, filled),
        Ok(_) => {}
        Err(e) => error!("Error storing the user data from Connect: {e}"),
    }
}
