use crate::{
    dao::body::{
        composition::BodyComposition, health::Health, measurement::BodyMeasurement,
        nutrition::Nutrition,
    },
    utils::{
        time::local_midnight,
        weight::{from_kg, to_kg},
    },
};

#[tauri_rs_ts_ipc::model]
#[serde(rename_all = "camelCase")]
pub struct BodyCompositionItem {
    pub date: u32,
    pub weight: f32,
    pub fat_ratio: f32,
    pub muscle_mass: f32,
    pub water_ratio: f32,
}

impl From<&BodyComposition> for BodyCompositionItem {
    fn from(value: &BodyComposition) -> Self {
        Self {
            date: value.date,
            weight: to_kg(value.weight),
            fat_ratio: value.fat_ratio,
            muscle_mass: to_kg(value.muscle_mass),
            water_ratio: value.water_ratio,
        }
    }
}

impl TryFrom<&BodyCompositionItem> for BodyComposition {
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn try_from(value: &BodyCompositionItem) -> Result<Self, Self::Error> {
        Ok(Self {
            date: local_midnight(value.date as i64).unwrap(),
            weight: from_kg(value.weight),
            fat_ratio: value.fat_ratio,
            muscle_mass: from_kg(value.muscle_mass),
            water_ratio: value.water_ratio,
        })
    }
}

/// Largest measurement accepted, in cm.
const MAX_MEASUREMENT: f32 = 300.0;

/// Body measurements taken on a day, in cm, each `None` if it wasn't measured.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BodyMeasurementsItem {
    /// Local midnight of the day, Unix seconds
    pub date: u32,
    pub neck: Option<f32>,
    pub chest: Option<f32>,
    pub waist: Option<f32>,
    pub hips: Option<f32>,
    pub arm: Option<f32>,
    pub thigh: Option<f32>,
}

impl From<&BodyMeasurement> for BodyMeasurementsItem {
    fn from(m: &BodyMeasurement) -> Self {
        let cm = |mm: Option<u16>| mm.map(|mm| mm as f32 / 10.0);
        Self {
            date: m.date,
            neck: cm(m.neck),
            chest: cm(m.chest),
            waist: cm(m.waist),
            hips: cm(m.hips),
            arm: cm(m.arm),
            thigh: cm(m.thigh),
        }
    }
}

impl TryFrom<&BodyMeasurementsItem> for BodyMeasurement {
    type Error = String;

    /// Fails without any measurement, or with one out of range.
    fn try_from(item: &BodyMeasurementsItem) -> Result<Self, Self::Error> {
        let mm = |cm: Option<f32>| match cm {
            // At least the millimeter it is stored in
            Some(cm) if !(0.1..=MAX_MEASUREMENT).contains(&cm) => {
                Err(format!("Measurement {cm} out of 0.1-{MAX_MEASUREMENT} cm"))
            }
            cm => Ok(cm.map(|cm| (cm * 10.0).round() as u16)),
        };
        let measurement = Self {
            date: local_midnight(item.date.into()).ok_or("Invalid date")?,
            neck: mm(item.neck)?,
            chest: mm(item.chest)?,
            waist: mm(item.waist)?,
            hips: mm(item.hips)?,
            arm: mm(item.arm)?,
            thigh: mm(item.thigh)?,
        };
        if [
            measurement.neck,
            measurement.chest,
            measurement.waist,
            measurement.hips,
            measurement.arm,
            measurement.thigh,
        ]
        .iter()
        .all(Option::is_none)
        {
            return Err("No measurement given".to_string());
        }
        Ok(measurement)
    }
}

/// Health metrics of a day from Garmin Connect, each `None` when Connect has no value. The sleep
/// and HRV are those of the night ending that morning.
#[tauri_rs_ts_ipc::model]
#[serde(rename_all = "camelCase")]
pub struct HealthItem {
    /// Local midnight of the day, Unix seconds
    pub date: u32,
    /// Average HRV of the night, in ms
    pub hrv: Option<u16>,
    /// Range of the balanced HRV baseline, in ms
    pub hrv_baseline_low: Option<u16>,
    pub hrv_baseline_high: Option<u16>,
    pub sleep_score: Option<u8>,
    /// Average stress level during the sleep, 0-100
    pub sleep_stress: Option<u8>,
    pub steps: Option<u32>,
    /// Steps to reach that day
    pub steps_goal: Option<u32>,
    /// Average stress level of the day, 0-100
    pub stress: Option<u8>,
    pub resting_hr: Option<u8>,
    pub body_battery_charged: Option<u8>,
    pub body_battery_drained: Option<u8>,
    pub body_battery_at_wake: Option<u8>,
    /// The last level of the day, or up to the download while it is pending
    pub body_battery_latest: Option<u8>,
    pub moderate_minutes: Option<u16>,
    pub vigorous_minutes: Option<u16>,
    /// Time in each stage of the sleep and awake during it, in seconds; the stages add up to the
    /// time asleep
    pub deep_sleep_seconds: Option<u32>,
    pub light_sleep_seconds: Option<u32>,
    pub rem_sleep_seconds: Option<u32>,
    pub awake_seconds: Option<u32>,
    /// Falling asleep and waking up, Unix seconds
    pub sleep_start: Option<u32>,
    pub sleep_end: Option<u32>,
    /// The day wasn't over when downloaded, so its totals are partial
    pub pending: bool,
}

impl From<&Health> for HealthItem {
    fn from(d: &Health) -> Self {
        Self {
            date: d.date,
            hrv: d.hrv,
            hrv_baseline_low: d.hrv_baseline_low,
            hrv_baseline_high: d.hrv_baseline_high,
            sleep_score: d.sleep_score,
            sleep_stress: d.sleep_stress,
            steps: d.steps,
            steps_goal: d.steps_goal,
            stress: d.stress,
            resting_hr: d.resting_hr,
            body_battery_charged: d.body_battery_charged,
            body_battery_drained: d.body_battery_drained,
            body_battery_at_wake: d.body_battery_at_wake,
            body_battery_latest: d.body_battery_latest,
            moderate_minutes: d.moderate_minutes,
            vigorous_minutes: d.vigorous_minutes,
            deep_sleep_seconds: d.deep_sleep_seconds,
            light_sleep_seconds: d.light_sleep_seconds,
            rem_sleep_seconds: d.rem_sleep_seconds,
            awake_seconds: d.awake_seconds,
            sleep_start: d.sleep_start,
            sleep_end: d.sleep_end,
            pending: d.pending,
        }
    }
}

/// Calories and macronutrients of a day, each `None` when neither Connect nor the user gave it.
#[tauri_rs_ts_ipc::model]
#[serde(rename_all = "camelCase")]
pub struct NutritionItem {
    /// Local midnight of the day, Unix seconds
    pub date: u32,
    /// Calories eaten, in kcal: those of the macronutrients if the user entered the three, or else
    /// those logged in Connect
    pub calories_consumed: Option<u16>,
    /// Calories burned by activity, in kcal, from Connect
    pub calories_active: Option<u16>,
    /// Calories burned in all, resting and active ones, in kcal, from Connect
    pub calories_total: Option<u16>,
    /// Macronutrients eaten, in grams: those the user entered, or else those logged in Connect
    pub protein: Option<u16>,
    pub carbs: Option<u16>,
    pub fat: Option<u16>,
    /// The macronutrients were entered by the user
    pub macros_entered: bool,
    /// The day wasn't over when downloaded, so its totals are partial
    pub pending: bool,
}

impl From<&Nutrition> for NutritionItem {
    fn from(d: &Nutrition) -> Self {
        let [protein, carbs, fat] = d.macros();
        Self {
            date: d.date,
            calories_consumed: d.calories_eaten(),
            calories_active: d.calories_active,
            calories_total: d.calories_total,
            protein,
            carbs,
            fat,
            macros_entered: d.macros_entered(),
            pending: d.pending.unwrap_or(false),
        }
    }
}
