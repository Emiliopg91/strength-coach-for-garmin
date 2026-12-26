use std::hash::Hash;

use crate::utils::weight::to_kg;
use crate::{
    dao::{
        activities::{Activity, data::HrZones, lap::ActivityLap, step::ActivityStep},
        exercises::Exercise,
        workouts::step::StepType,
    },
    dto::split_muscles,
};

#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Default)]
#[serde(rename_all = "camelCase")]
pub struct ActivityListItem {
    pub name: String,
    pub timestamp: u32,
    pub active_calories: u16,
    pub training_load: f32,
    pub sport: u8,
    pub sub_sport: u8,
    /// Whether any of its sets is a current personal record
    pub has_record: bool,
    /// Whether any of its sets was a personal record when performed, even if beaten since
    pub had_record: bool,
    /// Sum of the intensities of its sets, and how many have one, to average them over any period
    pub intensity_sum: u32,
    pub intensity_sets: u32,
    /// Sum of the best performance of each of its exercises, and how many exercises have one
    pub performance_sum: u32,
    pub performance_exercises: u32,
    pub timer_time: u32,
    pub has_sets: bool,
    /// Left out of the stats: its sets don't count for the exercises nor the muscles
    pub hide_stats: bool,
    /// Body Battery as it started and as it ended, if known. Only for the assistant: the lists of the
    /// app don't show it
    #[serde(skip)]
    pub body_battery: Option<(u8, u8)>,
}

impl From<&Activity> for ActivityListItem {
    fn from(value: &Activity) -> Self {
        Self {
            name: value.name.clone(),
            timestamp: value.date,
            active_calories: value.active_calories,
            training_load: value.training_load,
            sport: value.sport,
            sub_sport: value.sub_sport,
            has_record: false,
            had_record: false,
            intensity_sum: 0,
            intensity_sets: 0,
            performance_sum: 0,
            performance_exercises: 0,
            timer_time: value.timer_time,
            has_sets: false,
            hide_stats: value.hide_stats,
            body_battery: value.body_battery_start.zip(value.body_battery_end),
        }
    }
}
impl PartialEq for ActivityListItem {
    fn eq(&self, other: &Self) -> bool {
        self.timestamp == other.timestamp
    }
}
impl Eq for ActivityListItem {}
impl Hash for ActivityListItem {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.timestamp.hash(state);
    }
}

#[tauri_rs_ts_ipc::model]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActivityStepDto {
    pub ex_cat: Option<u16>,
    pub ex_id: Option<u16>,
    pub idx: u8,
    pub reps: Option<u16>,
    pub reps_ref: Option<u16>,
    /// In kg
    pub weight: Option<f32>,
    /// In kg
    pub weight_ref: Option<f32>,
    /// Current personal record of its exercise
    pub pr: bool,
    /// Personal record of its exercise when performed, even if beaten since
    pub was_pr: bool,
    /// Weight as a percentage of the estimated 1RM of its exercise as of the activity
    pub intensity: Option<u16>,
    /// 1RM estimated from the set as a percentage of the one of its exercise as of the activity
    pub performance: Option<u16>,
    pub kind: StepType,
    pub duration: Option<u32>,
    pub duration_ref: Option<u32>,
    /// Seconds since the start of the activity the set started at; `None` in activities imported
    /// before it was stored
    pub start_offset: Option<u32>,
}

impl From<&ActivityStep> for ActivityStepDto {
    fn from(value: &ActivityStep) -> Self {
        Self {
            ex_cat: value.ex_cat,
            ex_id: value.ex_id,
            idx: value.idx,
            reps: value.reps,
            reps_ref: value.reps_ref,
            weight: value.weight.map(to_kg),
            weight_ref: value.weight_ref.map(to_kg),
            pr: value.pr,
            was_pr: value.was_pr,
            intensity: value.intensity,
            performance: value.performance,
            kind: value.kind.clone(),
            duration: value.duration,
            duration_ref: value.duration_ref,
            start_offset: value.start_offset,
        }
    }
}

#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityLapDto {
    idx: u16,
    start_latitude: Option<i32>,
    start_longitude: Option<i32>,
}

impl From<&ActivityLap> for ActivityLapDto {
    fn from(value: &ActivityLap) -> Self {
        Self {
            idx: value.idx,
            start_latitude: value.start_latitude,
            start_longitude: value.start_longitude,
        }
    }
}

#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityDetails {
    pub name: String,

    pub timestamp: u32,

    pub timer_time: u32,
    pub active_time: u32,

    pub active_calories: u16,

    pub training_load: f32,
    pub aerobic_effect: Option<f32>,
    pub anaerobic_effect: Option<f32>,
    /// Body Battery as it started, `None` if not known
    pub body_battery_start: Option<u8>,
    /// Body Battery as it ended, `None` if not known
    pub body_battery_end: Option<u8>,
    pub sport: u8,
    pub sub_sport: u8,

    pub steps: Vec<ActivityStepDto>,
    pub heart_rates: Vec<Option<u8>>,
    /// Seconds since the start of the activity of each sample of `heart_rates`, `coordinates` and
    /// `speeds`; empty in activities imported before they were stored
    pub record_times: Vec<u32>,
    /// Heart rate zones as the device computed them; `None` for activities without them
    pub hr_zones: Option<HrZones>,
    pub coordinates: Vec<Option<(i32, i32)>>,
    pub laps: Vec<ActivityLapDto>,
    pub speeds: Vec<Option<f64>>,
    pub distance: Option<f64>,
    pub notes: String,

    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,

    pub device: Option<String>,
    pub connect_id: Option<String>,

    pub feeling: Option<u8>,
    pub rpe: Option<u8>,
    /// Whether it is left out of the strength stats
    pub hide_stats: bool,
    /// Whether it is left out of the progression report
    pub hide_report: bool,
}

/// Rounds samples to `1 / scale` precision so their JSON form stays short (e.g. `scale = 1000.0` keeps 3 decimals).
fn round_samples(samples: Vec<Option<f64>>, scale: f64) -> Vec<Option<f64>> {
    samples
        .into_iter()
        .map(|v| v.map(|v| (v * scale).round() / scale))
        .collect()
}

impl From<(&Activity, &[Exercise], &[ActivityStep], &[ActivityLap])> for ActivityDetails {
    fn from(
        (activity, exercises, steps, laps): (
            &Activity,
            &[Exercise],
            &[ActivityStep],
            &[ActivityLap],
        ),
    ) -> Self {
        let data = activity.data.as_ref();
        let (primary_muscles, secondary_muscles) = split_muscles(exercises);

        Self {
            name: activity.name.clone(),
            timestamp: activity.date,
            timer_time: activity.timer_time,
            active_time: activity.active_time,
            active_calories: activity.active_calories,
            training_load: activity.training_load,
            aerobic_effect: activity.aerobic_effect,
            anaerobic_effect: activity.anaerobic_effect,
            body_battery_start: activity.body_battery_start,
            body_battery_end: activity.body_battery_end,
            sport: activity.sport,
            sub_sport: activity.sub_sport,
            steps: steps.iter().map(ActivityStepDto::from).collect(),
            heart_rates: data.and_then(|d| d.get_heart_rates()).unwrap_or_default(),
            record_times: data.and_then(|d| d.get_record_times()).unwrap_or_default(),
            hr_zones: data.and_then(|d| d.get_hr_zones()),
            device: activity.device_obj.as_ref().map(|dev| dev.name.clone()),
            laps: laps.iter().map(ActivityLapDto::from).collect(),
            coordinates: data
                .and_then(|d| d.get_coordinates_semicircle())
                .unwrap_or_default(),
            speeds: data
                .and_then(|d| d.get_speeds())
                .map(|s| round_samples(s, 1000.0))
                .unwrap_or_default(),
            distance: activity.distance.map(|d| d / 1000_f64),
            notes: activity.notes.clone().unwrap_or_default(),
            primary_muscles,
            secondary_muscles,
            connect_id: activity.connect_id.clone(),
            feeling: activity.feeling,
            rpe: activity.rpe,
            hide_stats: activity.hide_stats,
            hide_report: activity.hide_report,
        }
    }
}

#[tauri_rs_ts_ipc::model]
#[serde(rename_all = "camelCase")]
pub struct ActivityUpdate {
    pub timestamp: u32,
    pub sets: Vec<ActivityStepDto>,
}

/// A set of an activity registered by hand.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NewActivitySet {
    /// `None` in the rests, in the kinds that can go without it, like a warm-up, and in a draft for
    /// the sets whose exercise the watch didn't recognize
    pub ex_cat: Option<u16>,
    pub ex_id: Option<u16>,
    pub kind: StepType,
    /// 0 in the sets by time
    pub reps: u16,
    pub reps_ref: Option<u16>,
    /// In kg
    pub weight: f32,
    /// In kg
    pub weight_ref: Option<f32>,
    /// In seconds, only in the sets by time and the rests, `None` in those that ended by hand
    pub duration: Option<u32>,
    pub duration_ref: Option<u32>,
}

/// What an activity registered by hand starts from, to be completed by the user.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct ActivityDraft {
    pub name: String,
    pub workout: Option<u16>,
    pub sets: Vec<NewActivitySet>,
}

/// A strength activity registered by hand.
#[tauri_rs_ts_ipc::model]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct NewActivity {
    pub name: String,
    pub workout: Option<u16>,
    /// Start, in Unix seconds
    pub timestamp: u32,
    /// In seconds
    pub duration: u32,
    /// Perceived effort (1-10)
    pub rpe: Option<u8>,
    /// 0-4
    pub feeling: Option<u8>,
    pub notes: Option<String>,
    pub sets: Vec<NewActivitySet>,
}

/// Daily activity of the last year by month and day of month (0-based): summed training load,
/// number of current records, number of activities and number of records already beaten of each day.
pub type HeatmapGrid = Vec<Vec<(f32, u16, u16, u16)>>;

/// Exercise sets that worked a muscle over a period, by the role the muscle had in each exercise,
/// the weeks of the period in which it was worked and the exercises that did it, unordered.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MuscleSets {
    pub primary: u32,
    pub secondary: u32,
    pub weeks: u32,
    pub exercises: Vec<MuscleWorkedBy>,
}

/// An exercise that worked a muscle, and whether as one of its primary ones.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MuscleWorkedBy {
    pub ex_cat: u16,
    pub ex_id: u16,
    pub is_primary: bool,
}

#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActivityLocation {
    pub activity: u32,
    pub location: String,
}
