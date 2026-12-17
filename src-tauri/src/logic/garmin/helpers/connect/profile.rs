use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, Runtime};
use tauri_plugin_log::log::{error, warn};
use tauri_rs_ts_ipc::TsEvent;

use crate::{ConnectHandle, dao::user::User, utils::events::UserChanged};

/// Whether the profile lacks some of what Connect can tell of the user.
pub(crate) async fn lacks_user_data(pool: &DatabasePool) -> bool {
    let user = User::get(pool).await;
    user.gender.is_none() || user.height.is_none() || user.birth_date.is_none()
}

/// Fills the gender, height and birth date the user hasn't set with those of their Connect
/// profile, without asking Connect if they set them all. Meant to run after what the user waits
/// for, as the request can be slow. Not worth telling the user about, so a failure is only logged.
pub(in crate::logic::garmin) async fn fill_user_data_from_connect<R: Runtime>(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    app: &AppHandle<R>,
) {
    if !lacks_user_data(pool).await {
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
        .run_in_transaction(async move |tx| Ok(User::fill(tx, &data).await?))
        .await
    {
        Ok(filled) if !filled.is_empty() => {
            let _ = UserChanged.emit(app);
        }
        Ok(_) => {}
        Err(e) => error!("Error storing the user data from Connect: {e}"),
    }
}
