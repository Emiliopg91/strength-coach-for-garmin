use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, warn};

use crate::{
    ConnectHandle, SettingsLock,
    dao::settings::{Settings, UserData},
    logic::{app::take_filled_user_data, events::EventSink},
};

/// Downloads what the Connect profile tells of the user: gender, height and birth date.
pub(in crate::logic::garmin) async fn fetch_user_data(
    connect: &ConnectHandle,
) -> Result<UserData, String> {
    connect.user_data().await.map_err(|e| e.to_string())
}

/// Stores what of `fetched` the user hadn't set. Not worth telling the user about, so a failure
/// is only logged.
pub(in crate::logic::garmin) async fn store_user_data(
    pool: &DatabasePool,
    settings: &SettingsLock,
    events: &EventSink,
    fetched: Result<UserData, String>,
) {
    let data = match fetched {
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
