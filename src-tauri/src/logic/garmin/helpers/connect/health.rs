use chrono::{DateTime, Days, Local};
use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info};

use crate::{ConnectHandle, dao::daily_health::DailyHealth};

/// Downloads the daily health metrics from the oldest day still pending, or else the day after the
/// newest stored one.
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
    let from = match (pending, last) {
        (Some(pending), _) => local_day(pending),
        (None, Some(last)) => local_day(last).map(|day| day + Days::new(1)),
        (None, None) => None,
    };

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
