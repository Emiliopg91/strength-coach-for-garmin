//! What the user eats: the totals of each day here, and the food log of Connect+ in the rest, with its
//! foods, meals and recipes.

pub mod custom_foods;
pub mod custom_meals;
pub mod foods;
pub mod recipes;

use std::collections::BTreeMap;

use chrono::NaiveDate;
use futures_util::stream::{self, StreamExt};
use tauri_plugin_log::log::{info, warn};

use super::{
    ConnectClient,
    body::health::{day_chunks, to_int},
    log_error, with_retry,
};
use crate::{
    dao::body::nutrition::Nutrition,
    garmin::connect::{
        client::{DailySummaries, DailySummary, GarminClient, NutritionLog},
        errors::{ConnectError, Result},
    },
    utils::time::date_midnight,
};

/// Food logs downloaded at once: their endpoint only takes a day.
const FOOD_LOG_CONCURRENCY: usize = 4;

/// The nutrition of a day as Connect tells it.
#[derive(Clone, Debug, PartialEq)]
pub struct DownloadedNutrition {
    pub day: Nutrition,
    /// Its food log was downloaded, so a day without macronutrients has none logged
    pub food_log: bool,
}

impl ConnectClient {
    /// Downloads the nutrition of each day from `from` (or the whole history the health metrics
    /// cover without it) to today, both included; today is marked pending.
    pub async fn list_nutrition(
        &self,
        from: Option<NaiveDate>,
    ) -> Result<Vec<DownloadedNutrition>> {
        info!("Listing daily nutrition...");

        let client = self.api_client().await?;
        let today = chrono::Local::now().date_naive();
        let mut days = Vec::new();
        for (start, end) in day_chunks(from, today) {
            let path =
                format!("/usersummary-service/v2/dailysummaries?startDate={start}&endDate={end}");
            let (summaries, logs) = futures_util::join!(
                with_retry(|| client.get_json_or_default::<DailySummaries>(&path)),
                fetch_food_logs(&client, start, end),
            );
            let summaries = summaries.map_err(|e| {
                log_error(
                    "Error fetching the daily nutrition",
                    ConnectError::FetchNutrition(e),
                )
            })?;
            days.extend(merge_nutrition(&summaries.data, &logs, today));
        }

        info!("Listed {} days of nutrition.", days.len());
        Ok(days)
    }
}

/// Food logs of the days from `start` to `end`. They only complete the daily summaries, so on an
/// error the days left are given up, without failing.
async fn fetch_food_logs(
    client: &GarminClient,
    start: NaiveDate,
    end: NaiveDate,
) -> Vec<NutritionLog> {
    let mut requests = stream::iter(start.iter_days().take_while(|day| *day <= end))
        .map(|day| async move {
            let path = format!("/nutrition-service/food/logs/{day}");
            with_retry(|| client.get_json_or_default::<NutritionLog>(&path)).await
        })
        .buffered(FOOD_LOG_CONCURRENCY);

    let mut logs = Vec::new();
    while let Some(log) = requests.next().await {
        match log {
            Ok(log) => logs.push(log),
            Err(e) => {
                warn!("Food logs not available, using the calories of the summaries: {e}");
                break;
            }
        }
    }
    logs
}

/// Joins the daily summaries and the food logs into one row per day, oldest first. Days from `today`
/// on are marked pending, as they aren't over.
pub fn merge_nutrition(
    summaries: &[DailySummary],
    logs: &[NutritionLog],
    today: NaiveDate,
) -> Vec<DownloadedNutrition> {
    let mut days: BTreeMap<NaiveDate, DownloadedNutrition> = BTreeMap::new();

    for s in summaries {
        if let Some(DownloadedNutrition { day, .. }) = day_row(&mut days, &s.calendar_date, today) {
            day.calories_consumed = to_int(s.calories.consumed_value);
            day.calories_active = to_int(s.calories.burned_active);
            day.calories_total = to_int(s.calories.burned_total);
        }
    }

    // The summaries may miss food logged in Connect itself, so the total of the log prevails
    for log in logs {
        let eaten = &log.daily_nutrition_content;
        if let Some(DownloadedNutrition { day, food_log }) =
            day_row(&mut days, &log.meal_date, today)
        {
            *food_log = true;
            day.calories_consumed = to_int(eaten.calories).or(day.calories_consumed);
            day.logged_protein = to_int(eaten.protein);
            day.logged_carbs = to_int(eaten.carbs);
            day.logged_fat = to_int(eaten.fat);
        }
    }

    days.into_values().collect()
}

/// Row of the day `date` (`YYYY-MM-DD`), added empty if missing; `None` if the date is invalid.
fn day_row<'a>(
    days: &'a mut BTreeMap<NaiveDate, DownloadedNutrition>,
    date: &str,
    today: NaiveDate,
) -> Option<&'a mut DownloadedNutrition> {
    let day = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let midnight = date_midnight(day)?;
    Some(days.entry(day).or_insert_with(|| DownloadedNutrition {
        day: Nutrition {
            date: midnight,
            pending: Some(day >= today),
            ..Default::default()
        },
        food_log: false,
    }))
}
