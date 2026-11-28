use rustyfit::{
    DecoderEvent, StreamingIterator,
    profile::{
        mesgdef,
        typedef::{DeviceIndex, ExerciseCategory, MesgNum, SetType},
    },
};

use crate::utils::weight::from_kg;
use crate::{
    dao::{
        activity::Activity,
        activity_data::ActivityData,
        activity_lap::ActivityLap,
        activity_step::ActivityStep,
        device::Device,
        exercise::Exercise,
        sport::Sport,
        sub_sport::SubSport,
        workout::Workout,
        workout_step::{StepType, WorkoutStep},
    },
    fit::parser::{
        FitParser,
        errors::{self, ParseFitFileError},
        workout::WorkoutAccumulator,
    },
};

impl TryFrom<FitParser> for Activity {
    type Error = errors::ParseFitFileError;
    fn try_from(mut value: FitParser) -> Result<Self, Self::Error> {
        let mut activity_data = ActivityAccumulator::new();
        let mut records = RecordAccumulator::new();
        let mut exercises = Vec::new();
        let mut sets_data = Vec::new();
        let mut laps = Vec::new();
        let mut workout = WorkoutAccumulator::default();
        let mut max_heart_rate = None;
        let mut device = None;
        let mut rpe = None;
        let mut feeling = None;

        let path_string = value.borrow_name().clone();

        value.with_stream_mut(|stream| -> errors::Result<()> {
            while let Some(event) = stream.next() {
                let event = event.map_err(|e| {
                    ParseFitFileError::FileReading(path_string.clone(), Box::new(e))
                })?;
                if let DecoderEvent::Message(msg) = event {
                    match msg.num {
                        MesgNum::WORKOUT => {
                            let workout_obj = mesgdef::Workout::from(msg);
                            // A non-strength workout only leaves the activity without workout_obj
                            let _ = workout.set_workout(&workout_obj);
                            activity_data.set_workout(workout_obj);
                        }
                        MesgNum::DEVICE_INFO => {
                            let device_info_obj = mesgdef::DeviceInfo::from(msg);
                            // The other indices are paired sensors, usually without serial
                            if device_info_obj.device_index == DeviceIndex::CREATOR
                                && device_info_obj.serial_number != 0
                            {
                                device = Some(Device::serial_from_unit_id(
                                    device_info_obj.serial_number as u64,
                                ));
                            }
                        }
                        MesgNum::SESSION => {
                            let activity_obj = mesgdef::Session::from(msg);
                            records.distance = activity_obj.total_distance_scaled();
                            if activity_obj.workout_rpe != u8::MAX {
                                rpe = Some(activity_obj.workout_rpe / 10);
                            }
                            if activity_obj.workout_feel != u8::MAX {
                                feeling = Some(activity_obj.workout_feel / 25);
                            }
                            activity_data.set_activity(activity_obj)?;
                        }
                        MesgNum::WORKOUT_STEP => {
                            let step_obj = mesgdef::WorkoutStep::from(msg);
                            workout.push_step(&step_obj);
                            handle_step_message(&step_obj, &mut exercises)
                        }
                        MesgNum::RECORD => {
                            let record_obj = mesgdef::Record::from(msg);
                            records.push(record_obj);
                        }
                        MesgNum::SET => {
                            let set_obj = mesgdef::Set::from(msg);
                            handle_set_message(set_obj, &mut sets_data);
                        }
                        MesgNum::LAP => {
                            let lap_obj = mesgdef::Lap::from(msg);
                            handle_lap_message(lap_obj, &mut laps);
                        }
                        MesgNum::TIME_IN_ZONE if max_heart_rate.is_none() => {
                            let zones_obj = mesgdef::TimeInZone::from(msg);
                            max_heart_rate = Some(zones_obj.max_heart_rate);
                        }
                        _ => {}
                    }
                }
            }
            Ok(())
        })?;

        let workout_obj = workout.build().ok();

        let mut step_idx = 0;
        let mut steps: Vec<_> = sets_data
            .into_iter()
            .map(|set| {
                let wkt_step = set
                    .step
                    .and_then(|idx| workout_obj.as_ref().and_then(|w| w.steps.get(idx)));
                let duration_ref = wkt_step.and_then(|s| s.time.flatten());
                // Without a workout step behind the set (free sessions), the set tells its exercise
                let exercise = match set.step {
                    Some(idx) if wkt_step.is_some() => exercises.get(idx).cloned().flatten(),
                    _ => set
                        .exercise
                        .map(|(category, id)| step_exercise(category, id)),
                };
                let kind = set_kind(wkt_step, exercise.is_some(), set.active);
                let SetData {
                    reps,
                    weight,
                    duration,
                    ..
                } = set;

                let res = if let Some(exercise) = exercise {
                    ActivityStep {
                        activity: activity_data.timestamp,
                        idx: step_idx,
                        ex_cat: Some(exercise.category),
                        ex_id: Some(exercise.id),
                        reps: Some(reps),
                        reps_ref: wkt_step.and_then(|s| s.reps.flatten()),
                        weight: Some(weight),
                        // Workout steps without a target weight store it as 0
                        weight_ref: wkt_step.and_then(|s| s.weight).filter(|w| *w > 0),
                        pr: false,
                        exercise: Some(exercise),
                        duration,
                        duration_ref,
                        kind,
                    }
                } else {
                    ActivityStep {
                        activity: activity_data.timestamp,
                        idx: step_idx,
                        ex_cat: None,
                        ex_id: None,
                        // Other kinds without exercise, like warm-ups or unrecognized sets of free
                        // sessions, are still done sets
                        reps: (kind != StepType::Rest).then_some(reps),
                        reps_ref: None,
                        weight: (kind != StepType::Rest).then_some(weight),
                        weight_ref: None,
                        pr: false,
                        exercise: None,
                        duration,
                        duration_ref,
                        kind,
                    }
                };
                step_idx += 1;
                res
            })
            .collect();

        // Drop trailing rest steps while the last two are both rests
        while let [.., a, b] = steps.as_slice()
            && a.kind == StepType::Rest
            && b.kind == StepType::Rest
        {
            steps.pop();
        }

        let mut lap_idx = 0;
        laps = laps
            .into_iter()
            .skip(1)
            .map(|mut l| {
                l.activity = activity_data.timestamp;
                l.idx = lap_idx;
                lap_idx += 1;
                l
            })
            .collect();

        records.timestamp = activity_data.timestamp;
        let distance = records.distance;
        let additional_data: Option<ActivityData> = records.into();
        // The zones max heart rate only means something with heart rate samples
        let max_hr = additional_data
            .as_ref()
            .is_some_and(|ad| ad.heart_rates.is_some())
            .then_some(max_heart_rate)
            .flatten();

        // A workout other than a strength one has no steps to keep, just its name: stored disabled,
        // so the activity still links to it
        let workout_obj = workout_obj.or_else(|| {
            activity_data.workout.clone().map(|name| Workout {
                id: 0,
                name,
                enabled: false,
                notes: None,
                connect_id: None,
                connect_created_time: None,
                steps: Vec::new(),
                progression: true,
            })
        });

        Ok(Activity {
            date: activity_data.timestamp,
            name: activity_data.workout.clone().unwrap_or_default(),
            workout_obj,
            // Set once the workout is stored, when the activity is
            workout: None,
            total_elapsed_time: activity_data.total_elapsed_time,
            timer_time: activity_data.timer_time,
            active_time: activity_data.active_time,
            active_calories: activity_data.total_calories - activity_data.metabolic_calories,
            metabolic_calories: Some(activity_data.metabolic_calories),
            steps,
            training_load: activity_data.training_load,
            sport: activity_data.sub_sport_obj.sport,
            sub_sport: activity_data.sub_sport_obj.id,
            sub_sport_obj: Some(activity_data.sub_sport_obj),
            laps,
            device,
            device_obj: None,
            data: additional_data,
            connect_id: None,
            rpe,
            feeling,
            distance,
            notes: None,
            max_hr,
        })
    }
}

/// Sets of steps without exercise are rests, unless their workout step says otherwise. Sets without
/// workout step (free sessions) are rests only when the watch recorded them as such.
fn set_kind(wkt_step: Option<&WorkoutStep>, has_exercise: bool, active: bool) -> StepType {
    match wkt_step.map(|s| &s.kind) {
        Some(
            kind @ (StepType::Warmup | StepType::Cooldown | StepType::Recovery | StepType::Other),
        ) => kind.clone(),
        _ if has_exercise => StepType::Exercise,
        None if active => StepType::Exercise,
        _ => StepType::Rest,
    }
}

fn handle_lap_message(msg: mesgdef::Lap, laps: &mut Vec<ActivityLap>) {
    let start_latitude = (msg.start_position_lat != i32::MAX).then_some(msg.start_position_lat);
    let start_longitude = (msg.start_position_long != i32::MAX).then_some(msg.start_position_long);

    laps.push(ActivityLap {
        activity: 0,
        idx: 0,
        start_latitude,
        start_longitude,
    });
}

/// A `set` message of the activity, as read from the FIT file.
struct SetData {
    /// Index of the workout step the set belongs to, `None` in free sessions
    step: Option<usize>,
    /// Whether the watch recorded it as a working set rather than a rest
    active: bool,
    reps: u16,
    weight: u16,
    duration: Option<u32>,
    /// Exercise (category and name) the watch recorded for the set itself
    exercise: Option<(u16, u16)>,
}

fn handle_set_message(msg: mesgdef::Set, sets_data: &mut Vec<SetData>) {
    let category = msg
        .category
        .first()
        .filter(|c| c.0 != u16::MAX && **c != ExerciseCategory::UNKNOWN);
    sets_data.push(SetData {
        step: (msg.wkt_step_index.0 != u16::MAX).then_some(msg.wkt_step_index.0 as usize),
        active: msg.set_type == SetType::ACTIVE,
        reps: if msg.repetitions != u16::MAX {
            msg.repetitions
        } else {
            0
        },
        weight: msg
            .weight_scaled()
            .map_or(0, |weight| from_kg(weight as f32)),
        duration: msg.duration_scaled().map(|d| d as u32),
        // An invalid name is the generic exercise of the category
        exercise: category.map(|c| {
            (
                c.0,
                msg.category_subtype.first().copied().unwrap_or(u16::MAX),
            )
        }),
    });
}

fn handle_step_message(msg: &mesgdef::WorkoutStep, exercises: &mut Vec<Option<Exercise>>) {
    // An invalid name is the generic exercise of the category, stored under that same id
    let exercise = (msg.exercise_category.0 != u16::MAX)
        .then(|| step_exercise(msg.exercise_category.0, msg.exercise_name));
    exercises.push(exercise);
}

/// Exercise of a step, identified only by its category and id.
fn step_exercise(category: u16, id: u16) -> Exercise {
    Exercise {
        category,
        id,
        unilateral: false,
        exercise_category: None,
        progression: false,
        reps: String::new(),
        weight: 0,
        muscles: vec![],
        notes: None,
        name: String::new(),
        dismissed_progression: None,
    }
}

/// Accumulates the activity-level scalar fields (from the `session`/`workout` FIT messages) in
/// place as they stream in, instead of threading them through a tuple return + destructuring
/// assignment back in `parse`.
struct ActivityAccumulator {
    workout: Option<String>,
    timestamp: u32,
    sub_sport_obj: SubSport,
    total_elapsed_time: u32,
    timer_time: u32,
    active_time: u32,
    training_load: f32,
    total_calories: u16,
    metabolic_calories: u16,
}

impl ActivityAccumulator {
    fn new() -> Self {
        Self {
            workout: None,
            timestamp: 0,
            sub_sport_obj: SubSport {
                id: 0,
                sport: 0,
                sport_obj: None,
            },
            total_elapsed_time: 0,
            timer_time: 0,
            active_time: 0,
            training_load: 0.0,
            total_calories: 0,
            metabolic_calories: 0,
        }
    }

    fn set_workout(&mut self, msg: mesgdef::Workout) {
        self.workout = Some(msg.wkt_name.to_string());
    }

    fn set_activity(&mut self, msg: mesgdef::Session) -> errors::Result<()> {
        self.timestamp = msg
            .timestamp
            .unix_timestamp()
            .ok_or_else(|| ParseFitFileError::MissingField("timestamp".to_string()))?
            as u32;

        let sport = msg.sport.0;
        if sport == u8::MAX {
            return Err(ParseFitFileError::MissingField("sport".to_string()));
        }
        let sub_sport = msg.sub_sport.0;
        if sub_sport == u8::MAX {
            return Err(ParseFitFileError::MissingField("sub_sport".to_string()));
        }
        self.sub_sport_obj = SubSport {
            id: sub_sport,
            sport,
            sport_obj: Some(Sport { id: sport }),
        };

        self.total_elapsed_time = msg
            .total_elapsed_time_scaled()
            .map(|v| v.round() as u32)
            .ok_or_else(|| ParseFitFileError::MissingField("total_elapsed_time".to_string()))?;

        // Without it, the timer is taken as running the whole activity
        self.timer_time = msg
            .total_timer_time_scaled()
            .map_or(self.total_elapsed_time, |v| v.round() as u32);

        self.active_time = msg.active_time_scaled().map_or(0_u32, |v| v.round() as u32);

        self.training_load = msg
            .training_load_peak_scaled()
            .map(|e| e as f32)
            .ok_or_else(|| ParseFitFileError::MissingField("training_load_peak".to_string()))?;

        self.total_calories = (msg.total_calories != u16::MAX)
            .then_some(msg.total_calories)
            .ok_or_else(|| ParseFitFileError::MissingField("total_calories".to_string()))?;

        self.metabolic_calories = (msg.metabolic_calories != u16::MAX)
            .then_some(msg.metabolic_calories)
            .ok_or_else(|| ParseFitFileError::MissingField("metabolic_calories".to_string()))?;

        Ok(())
    }
}

/// Accumulates per-record time series (HR, cadence, GPS, power, speed, respiration) across a
/// single streaming pass, resolving each field to its final scalar (with sentinel fallback, or
/// forward-filled for GPS).
#[derive(Default)]
struct RecordAccumulator {
    timestamp: u32,
    hrs: Vec<u8>,
    any_hr: bool,
    coords: Vec<(i32, i32)>,
    any_coord: bool,
    last_coord: (i32, i32),
    speeds: Vec<f64>,
    any_speed: bool,
    distance: Option<f64>,
}

impl RecordAccumulator {
    fn new() -> Self {
        Self {
            last_coord: (
                ActivityData::INVALID_POSITION,
                ActivityData::INVALID_POSITION,
            ),
            ..Default::default()
        }
    }

    fn push(&mut self, msg: mesgdef::Record) {
        self.any_hr |= msg.heart_rate != ActivityData::INVALID_HEAR_RATE;
        self.hrs.push(msg.heart_rate);

        if msg.position_lat != ActivityData::INVALID_POSITION
            && msg.position_long != ActivityData::INVALID_POSITION
        {
            self.last_coord = (msg.position_lat, msg.position_long);
            self.any_coord = true;
        }
        self.coords.push(self.last_coord);

        self.speeds
            .push(match msg.enhanced_speed_scaled().or(msg.speed_scaled()) {
                Some(v) => {
                    self.any_speed = true;
                    v
                }
                None => ActivityData::INVALID_SPEED,
            });
    }
}

impl From<RecordAccumulator> for Option<ActivityData> {
    fn from(value: RecordAccumulator) -> Self {
        let coords = value.any_coord.then_some(value.coords);
        let hrs = value.any_hr.then_some(value.hrs);
        let speeds = value.any_speed.then_some(value.speeds);

        if hrs.is_some() || coords.is_some() || speeds.is_some() {
            Some(ActivityData {
                activity: value.timestamp,
                heart_rates: hrs,
                coordinates: coords.map(|coords| ActivityData::build_coordinates_blob(&coords)),
                speeds: speeds.map(|speeds| ActivityData::build_speeds_blob(&speeds)),
            })
        } else {
            None
        }
    }
}
