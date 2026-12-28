//! What the tools return: compact JSON for a model to read, with names instead of ids, dates as
//! text and loads in the weight unit of the profile.

use std::collections::HashMap;

use chrono::{Local, LocalResult, NaiveDate, NaiveDateTime, TimeZone};
use serde::Serialize;

use crate::{
    dao::{
        activities::{data::ActivityData, step::ActivityStep},
        body::{health::Health, nutrition::Nutrition},
        user::WeightUnit,
        workouts::step::StepType,
    },
    dto::{
        activities::{ActivityDetails, ActivityStepDto, NewActivitySet},
        app::Settings,
        equipment::{EquipmentItem, LoadingIssue, LoadingIssueKind, ZoneLoading},
    },
    utils::{
        heart_rate::{SetHeartRate, sets_heart_rate},
        translations::{Languages, translate},
    },
};

const KG_TO_LB: f32 = 2.20462;

/// Names and units of the profile, to turn the data of the app into output.
#[derive(Clone, Copy)]
pub(crate) struct Units {
    pub lang: Languages,
    pounds: bool,
}

impl Units {
    pub fn new(settings: &Settings) -> Self {
        Self {
            lang: settings.language,
            pounds: matches!(settings.weight_unit, WeightUnit::Pounds),
        }
    }

    /// `kg` in the weight unit of the profile, to one decimal.
    pub fn weight(&self, kg: f32) -> f32 {
        let value = if self.pounds { kg * KG_TO_LB } else { kg };
        (value * 10.0).round() / 10.0
    }

    /// `value`, in the weight unit of the profile, in kg.
    pub fn kg(&self, value: f32) -> f32 {
        if self.pounds { value / KG_TO_LB } else { value }
    }

    /// Whether loads are in pounds.
    pub fn pounds(&self) -> bool {
        self.pounds
    }

    pub fn weight_unit(&self) -> &'static str {
        if self.pounds { "lb" } else { "kg" }
    }

    pub fn exercise(&self, category: u16, id: u16) -> String {
        translate(&format!("exercise_{category}_{id}"), self.lang)
    }

    pub fn muscle(&self, name: &str) -> String {
        translate(&format!("muscle_{name}"), self.lang)
    }

    pub fn muscles(&self, names: &[String]) -> Vec<String> {
        names.iter().map(|m| self.muscle(m)).collect()
    }

    pub fn text(&self, key: &str) -> String {
        translate(key, self.lang)
    }

    /// The set or step `step` of an activity.
    pub fn set(&self, step: &ActivityStepDto) -> SetOut {
        SetOut {
            index: step.idx,
            exercise: step
                .ex_cat
                .zip(step.ex_id)
                .map(|(c, i)| self.exercise(c, i)),
            kind: step_kind(&step.kind),
            reps: step.reps,
            weight: step.weight.map(|w| self.weight(w)),
            planned_reps: step.reps_ref,
            planned_weight: step.weight_ref.map(|w| self.weight(w)),
            seconds: step.duration,
            intensity_pct: step.intensity,
            performance_pct: step.performance,
            record: step.pr.then_some(true),
            was_record: (step.was_pr && !step.pr).then_some(true),
            heart_rate: None,
        }
    }

    /// The `steps`, each with its heart rate in `heart_rates` by index, if there.
    pub fn sets<'a>(
        &self,
        steps: impl IntoIterator<Item = &'a ActivityStepDto>,
        heart_rates: &HashMap<u8, SetHeartRate>,
    ) -> Vec<SetOut> {
        steps
            .into_iter()
            .map(|step| SetOut {
                heart_rate: heart_rates.get(&step.idx).map(|hr| SetHeartRateOut {
                    avg: hr.avg,
                    max: hr.max,
                    min: hr.min,
                    start: hr.first,
                    end: hr.last,
                }),
                ..self.set(step)
            })
            .collect()
    }
}

impl Units {
    /// The set `index` of the draft of an activity.
    pub fn draft_set(&self, index: usize, set: &NewActivitySet) -> DraftSetOut {
        DraftSetOut {
            index,
            kind: step_kind(&set.kind),
            exercise_id: set.ex_cat.zip(set.ex_id).map(|(c, i)| format!("{c}:{i}")),
            exercise: set.ex_cat.zip(set.ex_id).map(|(c, i)| self.exercise(c, i)),
            reps: Some(set.reps).filter(|r| *r > 0),
            weight: Some(set.weight)
                .filter(|w| *w > 0.0)
                .map(|w| self.weight(w)),
            seconds: set.duration,
        }
    }

    /// A piece of the gym equipment.
    pub fn equipment(&self, item: &EquipmentItem) -> EquipmentOut {
        let weight = |w: u16| self.weight(f32::from(w) / 100.0);
        EquipmentOut {
            id: item.id,
            zone_id: item.zone,
            kind: item.kind.as_str().to_string(),
            name: item.name.clone(),
            weight: weight(item.weight),
            weights: item.weights.iter().map(|&w| weight(w)).collect(),
            count: item.count,
            exercises: item.exercises,
        }
    }

    /// How an exercise is loaded in a zone, with the ids of the equipment `get_equipment` gives.
    pub fn loading(&self, ZoneLoading { zone, loading }: &ZoneLoading) -> LoadingOut {
        LoadingOut {
            zone_id: *zone,
            bar_id: loading.bar,
            ballast_id: loading.ballast,
            dumbbells: loading.dumbbells,
            bands: loading.bands,
            plates: loading.plates,
        }
    }

    /// What can't be loaded with the gym equipment.
    pub fn loading_issue(&self, issue: &LoadingIssue) -> LoadingIssueOut {
        LoadingIssueOut {
            kind: match issue.kind {
                LoadingIssueKind::Weight => "weight",
                LoadingIssueKind::Bars => "bars",
                LoadingIssueKind::Plates => "plates",
            },
            exercise_ids: issue
                .exercises
                .iter()
                .map(|e| format!("{}:{}", e.ex_cat, e.ex_id))
                .collect(),
            weight: issue.weight.map(|w| self.weight(w)),
            dumbbells: issue.dumbbells,
            nearest: issue.nearest.iter().map(|&w| self.weight(w)).collect(),
            steps: issue.steps.clone(),
        }
    }
}

pub(super) fn step_kind(kind: &StepType) -> &'static str {
    match kind {
        StepType::Exercise => "exercise",
        StepType::Warmup => "warmup",
        StepType::Recovery => "recovery",
        StepType::Cooldown => "cooldown",
        StepType::Rest => "rest",
        StepType::Other => "other",
        StepType::Repeat => "repeat",
    }
}

/// `timestamp` as local date and time.
pub(crate) fn date_time(timestamp: u32) -> String {
    Local
        .timestamp_opt(timestamp.into(), 0)
        .single()
        .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

/// `timestamp` as local date.
pub(super) fn date(timestamp: u32) -> String {
    Local
        .timestamp_opt(timestamp.into(), 0)
        .single()
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

/// Local midnight of `date`, given as `YYYY-MM-DD`.
pub(super) fn parse_date(date: &str) -> Result<u32, String> {
    let day = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d")
        .map_err(|_| format!("Invalid date '{date}', expected YYYY-MM-DD"))?;
    local_timestamp(day.and_hms_opt(0, 0, 0).unwrap(), date)
}

/// The local date and time `text`, given as `YYYY-MM-DD HH:MM`.
pub(crate) fn parse_date_time(text: &str) -> Result<u32, String> {
    let time = NaiveDateTime::parse_from_str(&text.trim().replacen('T', " ", 1), "%Y-%m-%d %H:%M")
        .map_err(|_| format!("Invalid date '{text}', expected YYYY-MM-DD HH:MM"))?;
    local_timestamp(time, text)
}

/// Unix seconds of the local `time`, given as `text`.
fn local_timestamp(time: NaiveDateTime, text: &str) -> Result<u32, String> {
    let time = match Local.from_local_datetime(&time) {
        LocalResult::Single(d) | LocalResult::Ambiguous(d, _) => d,
        LocalResult::None => return Err(format!("Invalid date '{text}'")),
    };
    u32::try_from(time.timestamp()).map_err(|_| format!("Date out of range '{text}'"))
}

/// Minutes in `seconds`, rounded.
pub(super) fn minutes(seconds: u32) -> u32 {
    (seconds + 30) / 60
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetOut {
    /// Position of the step in the activity, which `update_activity_sets` takes
    pub index: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise: Option<String>,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reps: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    /// What the workout programmed, when it differs from what was done
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned_reps: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned_weight: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
    /// Load as a percentage of the estimated 1RM of the exercise at the time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intensity_pct: Option<u16>,
    /// 1RM estimated from the set as a percentage of the one of the exercise at the time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_pct: Option<u16>,
    /// Current personal record of the exercise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<bool>,
    /// Personal record when performed, beaten since
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was_record: Option<bool>,
    /// Without the time of the samples or of the set, none
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heart_rate: Option<SetHeartRateOut>,
}

/// What an activity can be created from.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftOut {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workout_id: Option<u16>,
    /// What the source lasted, none if it isn't known
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    /// Current local date and time, to tell when the activity started
    pub now: String,
    pub sets: Vec<DraftSetOut>,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftSetOut {
    /// Position of the set in the draft, which `create_activity` takes
    pub index: usize,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reps: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
}

/// Heart rate while a set lasted, in bpm.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetHeartRateOut {
    pub avg: u8,
    pub max: u8,
    pub min: u8,
    /// At its start
    pub start: u8,
    /// At its end
    pub end: u8,
}

/// Heart rate of an activity.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HeartRateOut {
    pub avg: u8,
    pub max: u8,
    pub min: u8,
    /// Time in each zone, as the watch computed them; empty if it didn't
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<HrZoneOut>,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HrZoneOut {
    /// 1 to 5
    pub zone: u8,
    pub from_bpm: u8,
    pub to_bpm: u8,
    /// Zone 1 also holds the time below it
    pub minutes: f32,
}

/// The heart rate of each set of `details`, by index.
pub(crate) fn sets_heart_rate_of(details: &ActivityDetails) -> HashMap<u8, SetHeartRate> {
    let steps: Vec<_> = details
        .steps
        .iter()
        .map(|s| (s.idx, s.start_offset, s.duration))
        .collect();
    sets_heart_rate(&details.heart_rates, &details.record_times, &steps)
}

/// The heart rate of each set of the activities of `data`, by activity and index. `steps` has to
/// hold every step of those activities.
pub(crate) fn sets_heart_rate_by_activity(
    data: &[ActivityData],
    steps: &[ActivityStep],
) -> HashMap<u32, HashMap<u8, SetHeartRate>> {
    data.iter()
        .filter_map(|d| {
            let hrs = d.get_heart_rates()?;
            let times = d.get_record_times()?;
            let steps: Vec<_> = steps
                .iter()
                .filter(|s| s.activity == d.activity)
                .map(|s| (s.idx, s.start_offset, s.duration))
                .collect();
            Some((d.activity, sets_heart_rate(&hrs, &times, &steps)))
        })
        .collect()
}

/// The heart rate of the whole of `details`, `None` without samples. That of each set goes with it
/// (`Units::sets`).
pub(crate) fn heart_rate(details: &ActivityDetails) -> Option<HeartRateOut> {
    let valid: Vec<u8> = details.heart_rates.iter().flatten().copied().collect();
    let max = *valid.iter().max()?;
    let min = *valid.iter().min()?;
    let avg = valid.iter().map(|&hr| u32::from(hr)).sum::<u32>() / valid.len() as u32;
    let zones = details
        .hr_zones
        .as_ref()
        .filter(|z| z.boundaries.len() == 6 && z.times.len() == 5)
        .map(|z| {
            (0..5)
                .map(|i| HrZoneOut {
                    zone: i as u8 + 1,
                    from_bpm: z.boundaries[i],
                    to_bpm: z.boundaries[i + 1],
                    minutes: (z.times[i] as f32 / 6.0).round() / 10.0,
                })
                .collect()
        })
        .unwrap_or_default();
    Some(HeartRateOut {
        avg: avg as u8,
        max,
        min,
        zones,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProfileOut {
    pub weight_unit: &'static str,
    pub language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<u16>,
    pub daily_activity: String,
    pub weight_goal: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EquipmentOut {
    /// What the loading of the exercises refers to
    pub id: u16,
    /// Training zone it is at
    pub zone_id: u16,
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Of each one; of each ingot for ballast, the resistance for bands, the heaviest selectable one
    /// for adjustable dumbbells
    pub weight: f32,
    /// The ones that can be selected on adjustable dumbbells, lightest first
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub weights: Vec<f32>,
    /// Units, not pairs
    pub count: u8,
    /// Exercises loaded with it
    pub exercises: u16,
}

/// How an exercise is loaded with the equipment of a training zone.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LoadingOut {
    pub zone_id: u16,
    /// The barbell or dumbbell
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bar_id: Option<u16>,
    /// Worn full along with a bar; on its own, with the ingots that add up to the weight
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ballast_id: Option<u16>,
    /// Dumbbells held at once, sharing the weight; else one if unilateral, two if not
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dumbbells: Option<u8>,
    /// With the bands that add up to its weight
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bands: bool,
    /// With the plates that add up to its weight, held without a bar
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plates: bool,
}

/// What of a workout can't be loaded with the gym equipment.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LoadingIssueOut {
    /// "weight": the exercise can't be loaded at `weight`; "bars": a superset needs more bars than
    /// there are; "plates": a superset needs more plates at once than there are
    pub kind: &'static str,
    pub exercise_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    /// Dumbbells sharing the weight
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dumbbells: Option<u8>,
    /// Closest weights that can be loaded, below and above
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nearest: Vec<f32>,
    /// `index` of the workout steps that have it
    pub steps: Vec<u16>,
}

/// `sum` divided by `count`, rounded as the app shows it; `None` when it is 0.
pub(crate) fn average(sum: u32, count: u32) -> Option<u32> {
    (count > 0).then(|| (f64::from(sum) / f64::from(count)).round() as u32)
}

/// Average intensity of the sets of an activity, and average of the best performance of each of its
/// exercises, as the app shows them: the sets after the best one don't lower it with their fatigue.
pub(crate) fn average_percentages(steps: &[ActivityStepDto]) -> (Option<u32>, Option<u32>) {
    let (mut intensity, mut sets) = (0, 0);
    let mut best: HashMap<_, u16> = HashMap::new();
    for step in steps {
        if let Some(pct) = step.intensity {
            intensity += u32::from(pct);
            sets += 1;
        }
        if let Some(pct) = step.performance {
            let best = best.entry((step.ex_cat, step.ex_id)).or_default();
            *best = (*best).max(pct);
        }
    }
    (
        average(intensity, sets),
        average(
            best.values().map(|p| u32::from(*p)).sum(),
            best.len() as u32,
        ),
    )
}

/// Body Battery (5-100) along an activity
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BodyBatteryOut {
    pub start: u8,
    pub end: u8,
    /// Negative when the activity drained it
    pub change: i16,
}

impl From<(u8, u8)> for BodyBatteryOut {
    fn from((start, end): (u8, u8)) -> Self {
        Self {
            start,
            end,
            change: i16::from(end) - i16::from(start),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ActivitySummaryOut {
    /// What `get_activity` takes
    pub id: u32,
    pub date: String,
    pub name: String,
    pub sport: String,
    pub minutes: u32,
    /// Missing when not measured, as in the activities registered by hand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calories: Option<u16>,
    /// Missing when not measured, as in the activities registered by hand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub training_load: Option<f32>,
    /// Missing when the watch didn't record it, or it was at its minimum all along
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_battery: Option<BodyBatteryOut>,
    /// Left out by the user of the records, 1RM, history, muscle sets and progressions
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden_from_stats: bool,
    pub has_sets: bool,
    /// Whether any set is a current personal record
    pub has_record: bool,
    /// Average load of its sets as a percentage of the estimated 1RM of each exercise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_intensity_pct: Option<u32>,
    /// Average of the best performance of each exercise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_performance_pct: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ActivityOut {
    pub id: u32,
    pub date: String,
    pub name: String,
    pub sport: String,
    pub minutes: u32,
    pub active_minutes: u32,
    /// Missing when not measured, as in the activities registered by hand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calories: Option<u16>,
    /// Missing when not measured, as in the activities registered by hand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub training_load: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aerobic_effect: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anaerobic_effect: Option<f32>,
    /// Average load of its sets as a percentage of the estimated 1RM of each exercise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_intensity_pct: Option<u32>,
    /// Average of the best performance of each exercise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_performance_pct: Option<u32>,
    /// Missing when the watch didn't record it, or it was at its minimum all along
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_battery: Option<BodyBatteryOut>,
    /// Perceived effort, 1-10
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rpe: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feeling: Option<String>,
    /// Left out by the user of the records, 1RM, history, muscle sets and progressions
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden_from_stats: bool,
    /// Left out by the user of the progression report
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden_from_report: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub notes: String,
    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,
    /// Without a heart rate sensor, none
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heart_rate: Option<HeartRateOut>,
    pub sets: Vec<SetOut>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExerciseSummaryOut {
    /// What `get_exercise_history` takes
    pub id: String,
    pub name: String,
    /// Personal record, if it was ever done
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<RecordOut>,
    pub unilateral: bool,
    /// Whether some enabled workout programs it
    pub in_active_workout: bool,
    /// Whether it has a load progression suggestion pending
    pub progression_pending: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RecordOut {
    pub weight: f32,
    pub reps: u16,
    pub date: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LoadOut {
    pub weight: f32,
    pub reps: u16,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExerciseHistoryOut {
    pub id: String,
    pub name: String,
    pub unilateral: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<RecordOut>,
    pub progression_enabled: bool,
    /// Range of reps of its progression, e.g. "8-12"
    #[serde(skip_serializing_if = "String::is_empty")]
    pub progression_reps: String,
    /// Load added on each progression step
    pub progression_increment: f32,
    /// Where its progression stands: the highest load programmed for it in the enabled workouts
    /// with progression, if any programs it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progression_current: Option<LoadOut>,
    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// How it is loaded in each training zone where it uses equipment
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loadings: Vec<LoadingOut>,
    /// Newest first
    pub sessions: Vec<ExerciseSessionOut>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExerciseSessionOut {
    pub date: String,
    pub activity_id: u32,
    pub workout: String,
    /// Body weight at the time, if measured
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_weight: Option<f32>,
    pub sets: Vec<SetOut>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProgressionOut {
    pub exercise_id: String,
    pub exercise: String,
    /// "increase" the load or "deload" after a stall
    pub kind: &'static str,
    pub weight: f32,
    pub reps: u16,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BodyCompositionOut {
    pub date: String,
    pub weight: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fat_pct: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muscle_mass: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_pct: Option<f32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BodyMeasurementsOut {
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neck_cm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chest_cm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waist_cm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hips_cm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm_cm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thigh_cm: Option<f32>,
}

/// Health metrics of a day from Garmin Connect; those Connect has no value for are left out.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct HealthOut {
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hrv_ms: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hrv_baseline_low_ms: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hrv_baseline_high_ms: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sleep_score: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sleep_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sleep_stress: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deep_sleep_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light_sleep_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rem_sleep_minutes: Option<u32>,
    /// Awake during the sleep
    #[serde(skip_serializing_if = "Option::is_none")]
    pub awake_minutes: Option<u32>,
    /// Falling asleep and waking up, local date and time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sleep_start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sleep_end: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    /// Steps to reach that day
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps_goal: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stress: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resting_hr: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_battery_charged: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_battery_drained: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_battery_at_wake: Option<u8>,
    /// The last level of the day, or up to the download while it is pending
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_battery_latest: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moderate_minutes: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vigorous_minutes: Option<u16>,
    /// Eaten: of the macronutrients entered by the user, or logged in Connect
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calories_consumed_kcal: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calories_active_kcal: Option<u16>,
    /// Burned in all, resting and active ones
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calories_total_kcal: Option<u16>,
    /// Macronutrients eaten, entered by the user or logged in Connect
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protein_g: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carbs_g: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fat_g: Option<u16>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pending: bool,
}

/// Time asleep, the sum of the stages of the sleep; `None` without any.
fn asleep_seconds(d: &Health) -> Option<u32> {
    [
        d.deep_sleep_seconds,
        d.light_sleep_seconds,
        d.rem_sleep_seconds,
    ]
    .into_iter()
    .flatten()
    .reduce(|a, b| a + b)
}

impl HealthOut {
    /// The day at `day`, with its health metrics and its nutrition, each if there is any.
    pub fn new(day: u32, health: Option<&Health>, nutrition: Option<&Nutrition>) -> Self {
        let d = &health.cloned().unwrap_or_default();
        let n = &nutrition.cloned().unwrap_or_default();
        let [protein_g, carbs_g, fat_g] = n.macros();
        Self {
            date: date(day),
            hrv_ms: d.hrv,
            hrv_baseline_low_ms: d.hrv_baseline_low,
            hrv_baseline_high_ms: d.hrv_baseline_high,
            sleep_score: d.sleep_score,
            sleep_minutes: asleep_seconds(d).map(minutes),
            sleep_stress: d.sleep_stress,
            deep_sleep_minutes: d.deep_sleep_seconds.map(minutes),
            light_sleep_minutes: d.light_sleep_seconds.map(minutes),
            rem_sleep_minutes: d.rem_sleep_seconds.map(minutes),
            awake_minutes: d.awake_seconds.map(minutes),
            sleep_start: d.sleep_start.map(date_time),
            sleep_end: d.sleep_end.map(date_time),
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
            calories_consumed_kcal: n.calories_eaten(),
            calories_active_kcal: n.calories_active,
            calories_total_kcal: n.calories_total,
            protein_g,
            carbs_g,
            fat_g,
            pending: d.pending || n.pending == Some(true),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MuscleSetsOut {
    pub muscle: String,
    /// Sets where it is a primary muscle of the exercise
    pub primary_sets: u32,
    /// Sets where it is a secondary one
    pub secondary_sets: u32,
    /// Weeks of the period in which it was worked
    pub weeks_worked: u32,
    pub exercises: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WorkoutSummaryOut {
    /// What `get_workout` takes
    pub id: u16,
    pub name: String,
    /// Whether it is on the watch and progresses
    pub enabled: bool,
    pub sessions: u32,
    pub avg_minutes: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_session: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WorkoutOut {
    pub id: u16,
    pub name: String,
    pub enabled: bool,
    pub progression: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,
    pub steps: Vec<WorkoutStepOut>,
    /// Training zone whose equipment its plate notes are generated for; none are without it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_id: Option<u16>,
    /// What can't be loaded with the equipment of its zone
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loading_issues: Vec<LoadingIssueOut>,
    /// The latest ones, newest first
    pub recent_sessions: Vec<WorkoutSessionOut>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WorkoutStepOut {
    pub index: u16,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise: Option<String>,
    /// For a repeat step, how many times it repeats from `repeatFrom`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reps: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    /// Load as a percentage of the estimated 1RM, `weight` being what it resolves to now
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_rm_pct: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_from: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CatalogExerciseOut {
    pub id: String,
    pub name: String,
    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,
    /// Training zones where it is loaded with equipment (bars, plates…), which gets plate notes
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub zone_ids: Vec<u16>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WorkoutSessionOut {
    pub date: String,
    pub activity_id: u32,
    pub minutes: u32,
    /// Weight times reps of every set
    pub volume: f32,
    pub reps: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PlanOut {
    pub date: String,
    pub workout_id: u16,
    pub workout: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done_activity_id: Option<u32>,
}
