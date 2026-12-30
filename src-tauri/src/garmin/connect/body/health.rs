use std::collections::BTreeMap;

use chrono::{Days, NaiveDate};
use tauri_plugin_log::log::info;

use crate::garmin::connect::{ConnectClient, log_error, with_retry};
use crate::{
    dao::body::health::Health,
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
    pub async fn list_health(&self, from: Option<NaiveDate>) -> Result<Vec<Health>> {
        info!("Listing daily health metrics...");

        let client = self.api_client().await?;
        let today = chrono::Local::now().date_naive();

        let mut days = Vec::new();
        for (start, end) in day_chunks(from, today) {
            days.extend(Self::fetch_health_range(&client, start, end, today).await?);
        }

        info!("Listed {} days of health metrics.", days.len());
        Ok(days)
    }

    async fn fetch_health_range(
        client: &GarminClient,
        start: NaiveDate,
        end: NaiveDate,
        today: NaiveDate,
    ) -> Result<Vec<Health>> {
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
            with_retry(|| client.get_json_or_default::<DailySummaries>(&summaries_path)),
            with_retry(|| client.get_json_or_default::<Vec<SleepSummary>>(&sleep_path)),
            with_retry(|| client.get_json_or_default::<HrvSummaries>(&hrv_path)),
            with_retry(|| client.get_json_or_default::<Vec<BodyBatteryReport>>(&battery_path)),
        )
        .map_err(|e| {
            log_error(
                "Error fetching the daily health metrics",
                ConnectError::FetchHealth(e),
            )
        })?;

        Ok(merge_health(
            &summaries.data,
            &sleeps,
            &hrvs.hrv_summaries,
            &batteries,
            today,
        ))
    }
}

/// First and last day of each request from `from` (or the last `HEALTH_HISTORY_DAYS` without it) to
/// `today`, both included.
pub(in crate::garmin::connect) fn day_chunks(
    from: Option<NaiveDate>,
    today: NaiveDate,
) -> impl Iterator<Item = (NaiveDate, NaiveDate)> {
    let start = from.unwrap_or_else(|| today - Days::new(HEALTH_HISTORY_DAYS - 1));
    std::iter::successors(Some(start), |start| {
        Some(*start + Days::new(HEALTH_CHUNK_DAYS))
    })
    .take_while(move |start| *start <= today)
    .map(move |start| (start, (start + Days::new(HEALTH_CHUNK_DAYS - 1)).min(today)))
}

/// Joins the answers of the health endpoints into one row per day, oldest first. Days from `today`
/// on are marked pending, as they aren't over.
pub fn merge_health(
    summaries: &[DailySummary],
    sleeps: &[SleepSummary],
    hrvs: &[HrvSummary],
    batteries: &[BodyBatteryReport],
    today: NaiveDate,
) -> Vec<Health> {
    let mut days: BTreeMap<NaiveDate, Health> = BTreeMap::new();

    for s in summaries {
        if let Some(row) = day_row(&mut days, &s.calendar_date) {
            row.steps = to_int(s.movement.steps.value);
            row.steps_goal = to_int(s.movement.steps.goal);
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
            row.sleep_score = to_int(s.sleep_scores.overall.value);
            row.sleep_stress = to_int(s.avg_sleep_stress);
            row.sleep_start = s
                .sleep_start_timestamp_gmt
                .and_then(|ms| u32::try_from(ms / 1000).ok());
            row.sleep_end = s
                .sleep_end_timestamp_gmt
                .and_then(|ms| u32::try_from(ms / 1000).ok());
            sleep_stages(row, s);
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
            row.body_battery_latest = level_at(&b.body_battery_values_array, i64::MAX);
        }
    }

    days.into_iter()
        .map(|(day, row)| Health {
            pending: day >= today,
            ..row
        })
        .collect()
}

/// Fills the stages of the sleep of `row` from `s`, working out those Connect lacks: a single
/// stage missing is what the others leave of the time asleep, and the time awake what the time
/// asleep leaves of the time in bed.
fn sleep_stages(row: &mut Health, s: &SleepSummary) {
    row.deep_sleep_seconds = to_int(s.deep_sleep_seconds);
    row.light_sleep_seconds = to_int(s.light_sleep_seconds);
    row.rem_sleep_seconds = to_int(s.rem_sleep_seconds);
    row.awake_seconds = to_int(s.awake_sleep_seconds);

    let stages = [
        row.deep_sleep_seconds,
        row.light_sleep_seconds,
        row.rem_sleep_seconds,
    ];
    let known = stages.iter().flatten().sum::<u32>();
    let missing = stages.iter().filter(|s| s.is_none()).count();
    let asleep = to_int::<u32>(s.sleep_time_seconds).or((missing == 0).then_some(known));
    if missing == 1 {
        let missing = asleep.and_then(|asleep| asleep.checked_sub(known));
        if row.deep_sleep_seconds.is_none() {
            row.deep_sleep_seconds = missing;
        } else if row.light_sleep_seconds.is_none() {
            row.light_sleep_seconds = missing;
        } else {
            row.rem_sleep_seconds = missing;
        }
    }

    if row.awake_seconds.is_none()
        && let (Some(start), Some(end), Some(asleep)) = (row.sleep_start, row.sleep_end, asleep)
    {
        row.awake_seconds = end
            .checked_sub(start)
            .and_then(|in_bed| in_bed.checked_sub(asleep));
    }
}

/// Row of the day `date` (`YYYY-MM-DD`), added empty if missing; `None` if the date is invalid.
fn day_row<'a>(days: &'a mut BTreeMap<NaiveDate, Health>, date: &str) -> Option<&'a mut Health> {
    let day = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let midnight = date_midnight(day)?;
    Some(days.entry(day).or_insert_with(|| Health {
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
pub(crate) fn to_int<T: TryFrom<i64>>(value: Option<f64>) -> Option<T> {
    value
        .filter(|v| v.is_finite() && *v >= 0.0)
        .and_then(|v| T::try_from(v.round() as i64).ok())
}
