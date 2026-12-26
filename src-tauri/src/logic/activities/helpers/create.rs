use std::collections::{HashMap, HashSet};

use rusqlite_orm::rusqlite::{Connection, Transaction};

use crate::{
    dao::{
        activities::{Activity, step::ActivityStep},
        sports::sub_sport::{STRENGTH_SPORT, STRENGTH_SUB_SPORT},
        workouts::{
            Workout,
            step::{StepType, WorkoutStep},
        },
    },
    dto::activities::{ActivityDraft, NewActivity, NewActivitySet},
    logic::activities::helpers::import::{RefreshedStats, refresh_stats},
    utils::weight::{from_kg, to_kg},
};

/// Most sets an activity can have, as their index is stored in a byte.
const MAX_SETS: usize = u8::MAX as usize;

/// Sets to register an activity from the workout `id`, as if done as planned, `None` if there is no
/// such workout.
pub(crate) async fn workout_draft(
    conn: &Connection,
    id: u16,
) -> rusqlite_orm::errors::Result<Option<ActivityDraft>> {
    Ok(Workout::get_with_steps(conn, id)
        .await?
        .map(|workout| ActivityDraft {
            name: workout.name,
            workout: Some(id),
            sets: unrolled_steps(&workout.steps)
                .into_iter()
                .map(planned_set)
                .collect(),
        }))
}

/// Sets to register an activity from the one at `timestamp`, as they were done, `None` if there is
/// no such activity.
pub(crate) async fn activity_draft(
    conn: &Connection,
    timestamp: u32,
) -> rusqlite_orm::errors::Result<Option<ActivityDraft>> {
    Ok(Activity::get_full(conn, timestamp)
        .await?
        .map(|mut activity| {
            activity.steps.sort_by_key(|step| step.idx);
            ActivityDraft {
                name: activity.name,
                workout: activity.workout,
                sets: activity
                    .steps
                    .iter()
                    // Neither exercise nor reps: nothing was done
                    .filter(|step| {
                        step.kind != StepType::Exercise
                            || step.ex_cat.is_some()
                            || step.reps.is_some_and(|r| r > 0)
                    })
                    .map(done_set)
                    .collect(),
            }
        }))
}

/// The steps in the order they are done, rests included, with the blocks of the repeats as many
/// times as they say, nested ones too. Cut at the most sets an activity can have.
fn unrolled_steps(steps: &[WorkoutStep]) -> Vec<&WorkoutStep> {
    let mut unrolled: Vec<&WorkoutStep> = Vec::new();
    // Where each step starts in `unrolled`, by its index
    let mut starts = HashMap::new();
    for step in steps {
        starts.insert(step.idx, unrolled.len());
        match step.kind {
            StepType::Repeat => {
                let block = step.begin_idx.and_then(|begin| starts.get(&begin));
                if let (Some(&start), Some(times)) = (block, step.reps.flatten()) {
                    let block = unrolled[start..].to_vec();
                    let more = block.len() * usize::from(times.saturating_sub(1));
                    unrolled.extend(block.into_iter().cycle().take(more.min(MAX_SETS)));
                }
            }
            _ => unrolled.push(step),
        }
        unrolled.truncate(MAX_SETS);
    }
    unrolled
}

/// The set of a workout step done just as planned.
fn planned_set(step: &WorkoutStep) -> NewActivitySet {
    let reps = step.reps.flatten().filter(|reps| *reps > 0);
    // A step has a single target: the reps or the time
    let duration = step.time.flatten().filter(|d| reps.is_none() && *d > 0);
    let weight = step.weight.filter(|weight| *weight > 0).map(to_kg);
    NewActivitySet {
        ex_cat: step.ex_cat,
        ex_id: step.ex_id,
        kind: step.kind.clone(),
        reps: reps.unwrap_or_default(),
        reps_ref: reps,
        weight: weight.unwrap_or_default(),
        weight_ref: weight,
        duration,
        duration_ref: duration,
    }
}

/// The set of another activity done again. The time of the sets by reps isn't kept: it would count
/// in the pace of the exercise as if it had been measured.
fn done_set(step: &ActivityStep) -> NewActivitySet {
    let reps = step.reps.unwrap_or_default();
    NewActivitySet {
        ex_cat: step.ex_cat,
        ex_id: step.ex_id,
        kind: step.kind.clone(),
        reps,
        reps_ref: step.reps_ref,
        weight: step.weight.map(to_kg).unwrap_or_default(),
        weight_ref: step.weight_ref.map(to_kg),
        duration: step.duration.filter(|d| reps == 0 && *d > 0),
        duration_ref: step.duration_ref,
    }
}

/// Whether `set` has what its kind needs: an exercise and its reps or time, optional in the kinds
/// that can go without exercise, like a warm-up. The rests have no exercise, and maybe no time.
pub(crate) fn valid_set(set: &NewActivitySet) -> bool {
    let done = set.reps > 0 || set.duration.is_some_and(|d| d > 0);
    let valid = match (&set.kind, set.ex_cat, set.ex_id) {
        (StepType::Repeat, _, _) => false,
        (StepType::Rest, None, None) => true,
        (StepType::Rest, _, _) => false,
        (_, Some(_), Some(_)) => done,
        (kind, None, None) => *kind != StepType::Exercise,
        _ => false,
    };
    valid && set.weight.is_finite() && set.weight >= 0.0
}

/// Why `activity` can't be registered at `now` (Unix seconds), as a translation key, `None` if it
/// can.
pub(crate) fn invalid_reason(activity: &NewActivity, now: i64) -> Option<&'static str> {
    if i64::from(activity.timestamp) > now {
        return Some("new_activity_in_future");
    }
    let sets_valid = (1..=MAX_SETS).contains(&activity.sets.len())
        && activity.sets.iter().all(valid_set)
        // Not just rests and warm-ups
        && activity.sets.iter().any(|set| set.ex_cat.is_some());
    let valid = sets_valid
        && !activity.name.trim().is_empty()
        && activity.timestamp > 0
        && activity.duration > 0
        && activity.rpe.is_none_or(|rpe| (1..=10).contains(&rpe))
        && activity.feeling.is_none_or(|feeling| feeling <= 4);
    (!valid).then_some("new_activity_incomplete")
}

/// Stores a strength activity typed by the user, fulfilling the plan of its workout for that day if
/// there is one, and recomputes what derives from its sets. `None`, storing nothing, when there is
/// already an activity with that start.
pub(in crate::logic::activities) async fn store_new_activity(
    tx: &Transaction<'_>,
    new: NewActivity,
) -> rusqlite_orm::errors::Result<Option<RefreshedStats>> {
    let date = new.timestamp;
    if !Activity::get_existing_dates(tx, &[date]).await?.is_empty() {
        return Ok(None);
    }

    let mut activity = Activity::from(new);
    Activity::insert_full(tx, &mut activity, &mut HashMap::new()).await?;

    let exercises: HashSet<(u16, u16)> = activity
        .steps
        .iter()
        .filter_map(|step| step.ex_cat.zip(step.ex_id))
        .collect();
    Ok(Some(refresh_stats(tx, &exercises, &[date]).await?))
}

impl From<NewActivity> for Activity {
    /// Without what only a device measures: calories, load, samples or the time of the sets by reps.
    fn from(new: NewActivity) -> Self {
        let steps = (0..=u8::MAX)
            .zip(new.sets)
            .map(|(idx, set)| ActivityStep {
                activity: new.timestamp,
                idx,
                ex_cat: set.ex_cat,
                ex_id: set.ex_id,
                // As in the imported ones, the rests have neither
                reps: (set.kind != StepType::Rest).then_some(set.reps),
                reps_ref: set.reps_ref,
                weight: (set.kind != StepType::Rest).then(|| from_kg(set.weight)),
                weight_ref: set.weight_ref.map(from_kg),
                pr: false,
                was_pr: false,
                intensity: None,
                performance: None,
                duration: set.duration,
                duration_ref: set.duration_ref,
                start_offset: None,
                kind: set.kind,
                exercise: None,
            })
            .collect();

        Activity {
            date: new.timestamp,
            name: new.name.trim().to_string(),
            total_elapsed_time: new.duration,
            timer_time: new.duration,
            active_time: 0,
            active_calories: 0,
            metabolic_calories: None,
            training_load: 0.0,
            aerobic_effect: None,
            anaerobic_effect: None,
            body_battery_start: None,
            body_battery_end: None,
            device: None,
            workout: new.workout,
            sport: STRENGTH_SPORT,
            sub_sport: STRENGTH_SUB_SPORT,
            connect_id: None,
            feeling: new.feeling,
            rpe: new.rpe,
            distance: None,
            notes: new.notes.filter(|notes| !notes.trim().is_empty()),
            hide_stats: false,
            hide_report: false,
            steps,
            laps: Vec::new(),
            device_obj: None,
            data: None,
            sub_sport_obj: None,
            workout_obj: None,
            user_data: Default::default(),
        }
    }
}
