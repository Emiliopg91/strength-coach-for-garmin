use chrono::{DateTime, Days, Local, NaiveDate};
use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info};

use crate::{ConnectHandle, dao::body::daily_health::DailyHealth};

/// Latest days downloaded on every sync, today included, even if stored already: some of their data
/// may be completed later, as the food logged in Connect.
const REFRESHED_DAYS: u64 = 7;

/// First day to download, given the oldest day still `pending` and the `last` one stored: the first
/// of them that lacks final data, and at least the last [`REFRESHED_DAYS`]. `None`, for the whole
/// history, without any day stored.
pub(crate) fn first_day_to_fetch(
    pending: Option<NaiveDate>,
    last: Option<NaiveDate>,
    today: NaiveDate,
) -> Option<NaiveDate> {
    let missing = pending.or(last.map(|day| day + Days::new(1)))?;
    Some(missing.min(today - Days::new(REFRESHED_DAYS - 1)))
}

/// Downloads the daily health metrics from the first day that [`first_day_to_fetch`] tells.
pub(in crate::logic::garmin) async fn fetch_health(
    pool: &DatabasePool,
    connect: &ConnectHandle,
) -> Result<Vec<DailyHealth>, String> {
    let (pending, last) = pool
        .run_in_connection(async |conn| {
            Ok((
                DailyHealth::oldest_pending(conn).await?,
                DailyHealth::last_date(conn).await?,
            ))
        })
        .await
        .map_err(|e| e.to_string())?;
    let local_day = |ts: u32| {
        DateTime::from_timestamp(ts.into(), 0).map(|dt| dt.with_timezone(&Local).date_naive())
    };
    let from = first_day_to_fetch(
        pending.and_then(local_day),
        last.and_then(local_day),
        Local::now().date_naive(),
    );

    connect
        .list_daily_health(from)
        .await
        .map_err(|e| e.to_string())
}

/// Stores the days of `fetched`, replacing those already stored, and returns how many were written.
/// Failures are only logged, not notified: the metrics are downloaded again on the next sync.
pub(in crate::logic::garmin) async fn store_health(
    pool: &DatabasePool,
    fetched: Result<Vec<DailyHealth>, String>,
) -> Result<usize, String> {
    let res = match fetched {
        Ok(mut days) => pool
            .run_in_transaction(async move |tx| Ok(DailyHealth::upsert(tx, &mut days).await?))
            .await
            .map_err(|e| e.to_string()),
        Err(e) => Err(e),
    };
    match &res {
        Ok(stored) => info!("Stored {stored} days of health metrics"),
        Err(e) => error!("Error storing the daily health metrics: {e}"),
    }
    res
}
