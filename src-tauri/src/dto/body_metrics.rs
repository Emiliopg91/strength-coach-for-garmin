use crate::{
    dao::{body_metric::BodyMetric, daily_health::DailyHealth},
    utils::{
        time::local_midnight,
        weight::{from_kg, to_kg},
    },
};

#[tauri_rs_ts_ipc::model]
#[serde(rename_all = "camelCase")]
pub struct BodyMetricListItem {
    pub date: u32,
    pub weight: f32,
    pub fat_ratio: f32,
    pub muscle_mass: f32,
    pub water_ratio: f32,
}

impl From<&BodyMetric> for BodyMetricListItem {
    fn from(value: &BodyMetric) -> Self {
        Self {
            date: value.date,
            weight: to_kg(value.weight),
            fat_ratio: value.fat_ratio,
            muscle_mass: to_kg(value.muscle_mass),
            water_ratio: value.water_ratio,
        }
    }
}

impl TryFrom<&BodyMetricListItem> for BodyMetric {
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn try_from(value: &BodyMetricListItem) -> Result<Self, Self::Error> {
        Ok(Self {
            date: local_midnight(value.date as i64).unwrap(),
            weight: from_kg(value.weight),
            fat_ratio: value.fat_ratio,
            muscle_mass: from_kg(value.muscle_mass),
            water_ratio: value.water_ratio,
        })
    }
}

/// Health metrics of a day from Garmin Connect, each `None` when Connect has no value. The sleep
/// and HRV are those of the night ending that morning.
#[tauri_rs_ts_ipc::model]
#[serde(rename_all = "camelCase")]
pub struct DailyHealthItem {
    /// Local midnight of the day, Unix seconds
    pub date: u32,
    /// Average HRV of the night, in ms
    pub hrv: Option<u16>,
    /// Range of the balanced HRV baseline, in ms
    pub hrv_baseline_low: Option<u16>,
    pub hrv_baseline_high: Option<u16>,
    pub sleep_score: Option<u8>,
    /// Time asleep, in seconds
    pub sleep_seconds: Option<u32>,
    /// Average stress level during the sleep, 0-100
    pub sleep_stress: Option<u8>,
    pub steps: Option<u32>,
    /// Average stress level of the day, 0-100
    pub stress: Option<u8>,
    pub resting_hr: Option<u8>,
    pub body_battery_charged: Option<u8>,
    pub body_battery_drained: Option<u8>,
    pub body_battery_at_wake: Option<u8>,
    pub moderate_minutes: Option<u16>,
    pub vigorous_minutes: Option<u16>,
    /// The day wasn't over when downloaded, so its totals are partial
    pub pending: bool,
}

impl From<&DailyHealth> for DailyHealthItem {
    fn from(d: &DailyHealth) -> Self {
        Self {
            date: d.date,
            hrv: d.hrv,
            hrv_baseline_low: d.hrv_baseline_low,
            hrv_baseline_high: d.hrv_baseline_high,
            sleep_score: d.sleep_score,
            sleep_seconds: d.sleep_seconds,
            sleep_stress: d.sleep_stress,
            steps: d.steps,
            stress: d.stress,
            resting_hr: d.resting_hr,
            body_battery_charged: d.body_battery_charged,
            body_battery_drained: d.body_battery_drained,
            body_battery_at_wake: d.body_battery_at_wake,
            moderate_minutes: d.moderate_minutes,
            vigorous_minutes: d.vigorous_minutes,
            pending: d.pending,
        }
    }
}
