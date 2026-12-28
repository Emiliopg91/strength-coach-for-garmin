use std::collections::HashMap;

use rusqlite_orm::{database::DatabasePool, rusqlite::Connection};
use tauri_plugin_log::log::{error, info};

use super::health::resume_day;
use crate::{
    ConnectHandle, dao::body::nutrition::Nutrition, garmin::connect::nutrition::DownloadedNutrition,
};

/// Downloads the daily nutrition from the first day that lacks final data, as [`resume_day`] tells,
/// at least the `latest` days, whatever the health metrics stored.
pub(in crate::logic::garmin) async fn fetch_nutrition(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    latest: u64,
) -> Result<Vec<DownloadedNutrition>, String> {
    let (pending, last) = pool
        .run_in_connection(async |conn| {
            Ok((
                Nutrition::oldest_pending(conn).await?,
                Nutrition::last_downloaded(conn).await?,
            ))
        })
        .await
        .map_err(|e| e.to_string())?;

    connect
        .list_nutrition(resume_day(pending, last, latest))
        .await
        .map_err(|e| e.to_string())
}

/// Stores the days of `fetched`, keeping what the user entered on them, and returns how many were
/// written. Failures are only logged, not notified: the nutrition is downloaded again on the next sync.
pub(crate) async fn store_nutrition(
    pool: &DatabasePool,
    fetched: Result<Vec<DownloadedNutrition>, String>,
) -> Result<usize, String> {
    let res = match fetched {
        Ok(days) => pool
            .run_in_transaction(async move |tx| {
                let mut days = with_stored(tx, days).await?;
                Ok(Nutrition::upsert(tx, &mut days).await?)
            })
            .await
            .map_err(|e| e.to_string()),
        Err(e) => Err(e),
    };
    match &res {
        Ok(stored) => info!("Stored {stored} days of nutrition"),
        Err(e) => error!("Error storing the daily nutrition: {e}"),
    }
    res
}

/// The `downloaded` days with the macronutrients the user entered on them, and with the food logged
/// that was stored on those whose food log couldn't be downloaded this time.
async fn with_stored(
    conn: &Connection,
    downloaded: Vec<DownloadedNutrition>,
) -> rusqlite_orm::errors::Result<Vec<Nutrition>> {
    let dates = || downloaded.iter().map(|d| d.day.date);
    let Some(range) = dates().min().zip(dates().max()) else {
        return Ok(Vec::new());
    };
    let mut stored: HashMap<u32, Nutrition> = Nutrition::get_by_range(conn, Some(range))
        .await?
        .into_iter()
        .map(|day| (day.date, day))
        .collect();
    Ok(downloaded
        .into_iter()
        .map(|DownloadedNutrition { mut day, food_log }| {
            if let Some(stored) = stored.remove(&day.date) {
                if !food_log && stored.macros_logged() {
                    day.logged_protein = stored.logged_protein;
                    day.logged_carbs = stored.logged_carbs;
                    day.logged_fat = stored.logged_fat;
                    day.calories_consumed = stored.calories_consumed;
                }
                day.protein = stored.protein;
                day.carbs = stored.carbs;
                day.fat = stored.fat;
            }
            day
        })
        .collect())
}
