use std::collections::BTreeMap;

use chrono::{Days, NaiveDate};
use tauri_plugin_log::log::info;

use super::{ConnectClient, log_error, with_retry};
use crate::{
    dao::daily_health::DailyHealth,
    garmin::connect::{
        client::{
            BodyBatteryReport, DailySummaries, DailySummary, GarminClient, HrvSummaries,
            HrvSummary, SleepSummary,
        },
        errors::{ConnectError, Result},
    },
    utils::time::date_midnight,
};

/// Days asked for in each request: the summary endpoint refuses longer ranges.
const HEALTH_CHUNK_DAYS: u64 = 14;
/// Days of history downloaded when none is stored yet.
const HEALTH_HISTORY_DAYS: u64 = 90;

impl ConnectClient {
    /// Downloads the health metrics of each day from `from` (or the last `HEALTH_HISTORY_DAYS`
    /// without it) to today, both included; today is marked pending.
    pub async fn list_daily_health(&self, from: Option<NaiveDate>) -> Result<Vec<DailyHealth>> {
        info!("Listing daily health metrics...");

        let client = self.api_client().await?;
        let today = chrono::Local::now().date_naive();
        let mut start = from.unwrap_or_else(|| today - Days::new(HEALTH_HISTORY_DAYS - 1));

        let mut days = Vec::new();
        while start <= today {
            let end = (start + Days::new(HEALTH_CHUNK_DAYS - 1)).min(today);
            days.extend(Self::fetch_health_range(&client, start, end, today).await?);
            start = end + Days::new(1);
        }

        info!("Listed {} days of health metrics.", days.len());
        Ok(days)
    }

    async fn fetch_health_range(
        client: &GarminClient,
        start: NaiveDate,
        end: NaiveDate,
        today: NaiveDate,
    ) -> Result<Vec<DailyHealth>> {
        let (start, end) = (start.format("%Y-%m-%d"), end.format("%Y-%m-%d"));
        let summaries_path =
            format!("/usersummary-service/v2/dailysummaries?startDate={start}&endDate={end}");
        let sleep_path = format!(
            "/sleep-service/sleep/dailySleepSummariesByDate?startDate={start}&endDate={end}"
        );
        let hrv_path = format!("/hrv-service/hrv/daily/{start}/{end}");
        let battery_path = format!(
            "/wellness-service/wellness/bodyBattery/reports/daily?startDate={start}&endDate={end}"
        );

        let (summaries, sleeps, hrvs, batteries) = futures_util::try_join!(
            with_retry(|| client.get_json::<DailySummaries>(&summaries_path)),
            with_retry(|| client.get_json::<Vec<SleepSummary>>(&sleep_path)),
            with_retry(|| client.get_json::<HrvSummaries>(&hrv_path)),
            with_retry(|| client.get_json::<Vec<BodyBatteryReport>>(&battery_path)),
        )
        .map_err(|e| {
            log_error(
                "Error fetching the daily health metrics",
                ConnectError::FetchHealth(e),
            )
        })?;

        Ok(merge_daily_health(
            &summaries.data,
            &sleeps,
            &hrvs.hrv_summaries,
            &batteries,
            today,
        ))
    }
}

/// Joins the answers of the health endpoints into one row per day, oldest first. Days from `today`
/// on are marked pending, as they aren't over.
pub fn merge_daily_health(
    summaries: &[DailySummary],
    sleeps: &[SleepSummary],
    hrvs: &[HrvSummary],
    batteries: &[BodyBatteryReport],
    today: NaiveDate,
) -> Vec<DailyHealth> {
    let mut days: BTreeMap<NaiveDate, DailyHealth> = BTreeMap::new();

    for s in summaries {
        if let Some(row) = day_row(&mut days, &s.calendar_date) {
            row.steps = to_int(s.movement.steps.value);
            row.resting_hr = to_int(s.heart_rate.resting_value);
            row.stress = to_int(s.stress.avg_level);
            row.moderate_minutes = to_int(s.intensity_minutes.moderate);
            row.vigorous_minutes = to_int(s.intensity_minutes.vigorous);
        }
    }

    // End of the sleep of each day, to read the Body Battery at wake time
    let mut sleep_ends: BTreeMap<&str, i64> = BTreeMap::new();
    for s in sleeps {
        if let Some(row) = day_row(&mut days, &s.calendar_date) {
            row.sleep_seconds = to_int(s.sleep_time_seconds);
            row.sleep_score = to_int(s.sleep_scores.overall.value);
            row.sleep_stress = to_int(s.avg_sleep_stress);
            if let Some(end) = s.sleep_end_timestamp_gmt {
                sleep_ends.insert(&s.calendar_date, end);
            }
        }
    }

    for h in hrvs {
        if let Some(row) = day_row(&mut days, &h.calendar_date) {
            row.hrv = to_int(h.last_night_avg);
            let baseline = h.baseline.as_ref();
            row.hrv_baseline_low = to_int(baseline.and_then(|b| b.balanced_low));
            row.hrv_baseline_high = to_int(baseline.and_then(|b| b.balanced_upper));
        }
    }

    for b in batteries {
        if let Some(row) = day_row(&mut days, &b.date) {
            row.body_battery_charged = to_int(b.charged);
            row.body_battery_drained = to_int(b.drained);
            row.body_battery_at_wake = sleep_ends
                .get(b.date.as_str())
                .and_then(|end| level_at(&b.body_battery_values_array, *end));
        }
    }

    days.into_iter()
        .map(|(day, row)| DailyHealth {
            pending: day >= today,
            ..row
        })
        .collect()
}

/// Row of the day `date` (`YYYY-MM-DD`), added empty if missing; `None` if the date is invalid.
fn day_row<'a>(
    days: &'a mut BTreeMap<NaiveDate, DailyHealth>,
    date: &str,
) -> Option<&'a mut DailyHealth> {
    let day = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let midnight = date_midnight(day)?;
    Some(days.entry(day).or_insert_with(|| DailyHealth {
        date: midnight,
        ..Default::default()
    }))
}

/// Body Battery level at `time` (epoch milliseconds): the last one logged up to then. The values
/// are only sent when the level changes, so the last before waking up is the level on waking.
fn level_at(values: &[Vec<Option<f64>>], time: i64) -> Option<u8> {
    values
        .iter()
        .filter_map(|pair| Some((pair.first().copied()??, pair.get(1).copied()??)))
        .filter(|(ts, _)| *ts as i64 <= time)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, level)| to_int(Some(level)))
}

/// A non-negative number Connect sent, as the integer type of its column.
fn to_int<T: TryFrom<i64>>(value: Option<f64>) -> Option<T> {
    value
        .filter(|v| v.is_finite() && *v >= 0.0)
        .and_then(|v| T::try_from(v.round() as i64).ok())
}
