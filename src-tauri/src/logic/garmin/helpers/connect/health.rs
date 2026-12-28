use std::collections::HashMap;

use chrono::{DateTime, Days, Local, NaiveDate};
use rusqlite_orm::{database::DatabasePool, rusqlite::Connection};
use tauri_plugin_log::log::{error, info};

use crate::{ConnectHandle, dao::body::health::Health};

/// Latest days downloaded on every sync, today included, even if stored already: some of their data
/// may be completed later, as the food logged in Connect.
pub(crate) const SYNCED_DAYS: u64 = 7;
/// The same for the refresh in the background, frequent enough to only follow the current day.
pub(crate) const REFRESHED_DAYS: u64 = 1;

/// First day to download, given the oldest day still `pending` and the `last` one stored: the first
/// of them that lacks final data, and at least the `latest` days. `None`, for the whole history, without any day stored.
pub(crate) fn first_day_to_fetch(
    pending: Option<NaiveDate>,
    last: Option<NaiveDate>,
    today: NaiveDate,
    latest: u64,
) -> Option<NaiveDate> {
    let missing = pending.or(last.map(|day| day + Days::new(1)))?;
    Some(missing.min(today - Days::new(latest - 1)))
}

/// First day to download, as [`first_day_to_fetch`] tells, given the local midnights of the oldest day
/// still `pending` and the `last` one downloaded.
pub(super) fn resume_day(
    pending: Option<u32>,
    last: Option<u32>,
    latest: u64,
) -> Option<NaiveDate> {
    let local_day = |ts: u32| {
        DateTime::from_timestamp(ts.into(), 0).map(|dt| dt.with_timezone(&Local).date_naive())
    };
    first_day_to_fetch(
        pending.and_then(local_day),
        last.and_then(local_day),
        Local::now().date_naive(),
        latest,
    )
}

/// Downloads the daily health metrics from the first day that [`first_day_to_fetch`] tells, at least
/// the `latest` days.
pub(in crate::logic::garmin) async fn fetch_health(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    latest: u64,
) -> Result<Vec<Health>, String> {
    let (pending, last) = pool
        .run_in_connection(async |conn| {
            Ok((
                Health::oldest_pending(conn).await?,
                Health::last_date(conn).await?,
            ))
        })
        .await
        .map_err(|e| e.to_string())?;
    connect
        .list_health(resume_day(pending, last, latest))
        .await
        .map_err(|e| e.to_string())
}

/// Stores the days of `fetched`, replacing those already stored but for the Body Battery levels Connect
/// no longer has, and returns how many were written.
/// Failures are only logged, not notified: the metrics are downloaded again on the next sync.
pub(crate) async fn store_health(
    pool: &DatabasePool,
    fetched: Result<Vec<Health>, String>,
) -> Result<usize, String> {
    let res = match fetched {
        Ok(mut days) => pool
            .run_in_transaction(async move |tx| {
                keep_stored(tx, &mut days).await?;
                Ok(Health::upsert(tx, &mut days).await?)
            })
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

/// Fills in `days` what is stored and Connect doesn't tell: the Body Battery levels along the
/// day after some months.
async fn keep_stored(conn: &Connection, days: &mut [Health]) -> rusqlite_orm::errors::Result<()> {
    let dates = || days.iter().map(|day| day.date);
    let Some(range) = dates().min().zip(dates().max()) else {
        return Ok(());
    };
    let stored: HashMap<u32, Health> = Health::get_by_range(conn, Some(range))
        .await?
        .into_iter()
        .map(|day| (day.date, day))
        .collect();
    for day in days {
        if let Some(stored) = stored.get(&day.date) {
            day.body_battery_at_wake = day.body_battery_at_wake.or(stored.body_battery_at_wake);
            day.body_battery_latest = day.body_battery_latest.or(stored.body_battery_latest);
        }
    }
    Ok(())
}
