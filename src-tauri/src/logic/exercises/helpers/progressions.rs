use std::collections::{HashMap, HashSet};

use rusqlite_orm::rusqlite::Connection;

use crate::{
    dao::{
        activity_step::ActivityStep, exercise::Exercise, workout::Workout,
        workout_step::WorkoutStep,
    },
    dto::exercises::ProgressionSuggestion,
};

/// Pending suggestion for the exercise, `None` if it doesn't exist, has progression disabled or
/// has nothing to suggest.
pub(crate) async fn fetch_progression_suggestion(
    conn: &Connection,
    category: u16,
    id: u16,
) -> rusqlite_orm::errors::Result<Option<ProgressionSuggestion>> {
    let Some(exercise) = Exercise::get(conn, category, id).await? else {
        return Ok(None);
    };
    Ok(suggestions_for(conn, [&exercise])
        .await?
        .remove(&(exercise.category, exercise.id)))
}

/// Highest load programmed for the exercise across the workouts with progression, `None` if none
/// of them programs it.
pub(in crate::logic::exercises) async fn fetch_progression_status(
    conn: &Connection,
    category: u16,
    id: u16,
) -> rusqlite_orm::errors::Result<Option<ProgressionSuggestion>> {
    let workouts = Workout::with_progression(conn).await?;
    Ok(WorkoutStep::get_highest_load(conn, category, id, &workouts)
        .await?
        .map(|(weight, reps)| ProgressionSuggestion {
            weight,
            reps,
            stall: false,
        }))
}

/// Pending suggestions of the exercises with progression enabled, by key: raising the load or,
/// for those with no raise, going back to a lighter one after a stall.
pub(crate) async fn progression_suggestions(
    conn: &Connection,
) -> rusqlite_orm::errors::Result<HashMap<(u16, u16), ProgressionSuggestion>> {
    let candidates = Exercise::get_progression_candidates(conn).await?;
    suggestions_for(conn, &candidates).await
}

/// Pending suggestions for the already loaded `exercises`, by key: raising the load or, for those
/// with no raise, going back to a lighter one after a stall. Takes four queries whatever the number
/// of exercises.
pub(super) async fn suggestions_for<'a>(
    conn: &Connection,
    exercises: impl IntoIterator<Item = &'a Exercise>,
) -> rusqlite_orm::errors::Result<HashMap<(u16, u16), ProgressionSuggestion>> {
    let exercises: Vec<&Exercise> = exercises.into_iter().collect();
    let mut suggestions = progression_suggestions_for(conn, exercises.iter().copied()).await?;

    // A raise rules over a deload, so only the exercises without one are checked for a stall
    let without_raise: Vec<&Exercise> = exercises
        .into_iter()
        .filter(|e| !suggestions.contains_key(&(e.category, e.id)))
        .collect();
    suggestions.extend(deload_suggestions_for(conn, without_raise).await?);

    Ok(suggestions)
}

/// Which of the exercises in `keys` currently have a suggestion, in two queries plus one to load
/// them, whatever their number.
pub(crate) async fn progression_suggestions_among(
    conn: &Connection,
    keys: &HashSet<(u16, u16)>,
) -> rusqlite_orm::errors::Result<HashSet<(u16, u16)>> {
    let exercises = Exercise::get_by_keys(conn, keys).await?;
    Ok(progression_suggestions_for(conn, &exercises)
        .await?
        .into_keys()
        .collect())
}

/// Dismisses the progression suggestion of the exercise, keeping it hidden until an activity newer
/// than its latest one.
pub(crate) async fn dismiss_progression(
    conn: &Connection,
    category: u16,
    id: u16,
) -> rusqlite_orm::errors::Result<()> {
    let keys: HashSet<(u16, u16)> = [(category, id)].into();
    let latest = ActivityStep::get_latest_exercise_sets(conn, &keys, 1)
        .await?
        .first()
        .map(|step| step.activity);
    Exercise::set_dismissed_progression(conn, category, id, latest).await
}

/// Whether any exercise with progression enabled currently has a suggestion pending.
pub(in crate::logic::exercises) async fn any_progression_suggestion(
    conn: &Connection,
) -> rusqlite_orm::errors::Result<bool> {
    progression_suggestions(conn)
        .await
        .map(|suggested| !suggested.is_empty())
}

/// A performed set, as weight (0 if unloaded) and reps.
/// `(weight in tenths of a kg, reps)`
type Set = (u16, u16);

/// Pending suggestions for the already loaded `exercises`, by key. Exercises with progression
/// disabled, nothing to suggest or the suggestion dismissed are left out. Takes two queries
/// whatever the number of exercises.
pub(super) async fn progression_suggestions_for<'a>(
    conn: &Connection,
    exercises: impl IntoIterator<Item = &'a Exercise>,
) -> rusqlite_orm::errors::Result<HashMap<(u16, u16), ProgressionSuggestion>> {
    let exercises: HashMap<(u16, u16), &Exercise> = exercises
        .into_iter()
        .filter(|e| e.progression)
        .map(|e| ((e.category, e.id), e))
        .collect();
    if exercises.is_empty() {
        return Ok(HashMap::new());
    }

    // Latest activity of each exercise and its sets
    let keys: HashSet<(u16, u16)> = exercises.keys().copied().collect();
    let mut latest: HashMap<(u16, u16), (u32, Vec<Set>)> = HashMap::new();
    for step in ActivityStep::get_latest_exercise_sets(conn, &keys, 1).await? {
        // Only exercise steps of the given keys come back, so both ids are set
        let (Some(ex_cat), Some(ex_id)) = (step.ex_cat, step.ex_id) else {
            continue;
        };
        latest
            .entry((ex_cat, ex_id))
            .or_insert_with(|| (step.activity, Vec::new()))
            .1
            .push((
                step.weight.unwrap_or_default(),
                step.reps.unwrap_or_default(),
            ));
    }

    // A suggestion dismissed on the latest activity stays hidden until a newer one
    let candidates: HashMap<(u16, u16), ProgressionSuggestion> = latest
        .iter()
        .filter_map(|(key, (activity, sets))| {
            let exercise = exercises.get(key)?;
            if exercise.dismissed_progression == Some(*activity) {
                return None;
            }
            Some((*key, suggestion_from_sets(exercise, sets)?))
        })
        .collect();
    if candidates.is_empty() {
        return Ok(HashMap::new());
    }

    // Steps of disabled workouts don't count: they alone would suggest what is already programmed
    let keys: HashSet<(u16, u16)> = candidates.keys().copied().collect();
    let mut pending = HashSet::new();
    for (key, weight, reps) in WorkoutStep::get_programmed_loads(conn, &keys).await? {
        let Some(suggestion) = candidates.get(&key) else {
            continue;
        };
        // Steps programmed below the suggestion, those already at or above it never lowered
        if weight < suggestion.weight || (weight == suggestion.weight && reps < suggestion.reps) {
            pending.insert(key);
        }
    }

    Ok(candidates
        .into_iter()
        .filter(|(key, _)| pending.contains(key))
        .collect())
}

/// Load to suggest for `exercise` given the `sets` of its latest activity, `None` if they don't
/// share a weight or don't all reach its rep range.
fn suggestion_from_sets(exercise: &Exercise, sets: &[Set]) -> Option<ProgressionSuggestion> {
    let &(weight, _) = sets.first()?;
    if sets.iter().any(|&(w, _)| w != weight) {
        return None;
    }

    let range = rep_range(exercise);
    if range.is_empty() {
        return None;
    }

    // Index of the highest range step reached by each set; every set must reach the range and the weakest one rules
    let bracket = sets
        .iter()
        .map(|&(_, reps)| {
            let reps = if exercise.unilateral { reps / 2 } else { reps };
            range.iter().rposition(|&r| reps >= r)
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .min()?;

    let (weight, reps) = match bracket {
        i if i == range.len() - 1 => (weight.saturating_add(exercise.weight), range[0]),
        i => (weight, range[i + 1]),
    };
    Some(ProgressionSuggestion {
        weight,
        reps: if exercise.unilateral { reps * 2 } else { reps },
        stall: false,
    })
}

/// Rep range of `exercise`, from its lowest step to its highest.
fn rep_range(exercise: &Exercise) -> Vec<u16> {
    exercise
        .reps
        .split('-')
        .filter_map(|s| s.parse::<u16>().ok())
        .collect()
}

/// Fewest latest activities an exercise must miss its rep targets in to count as stalled.
const STALL_ACTIVITIES: usize = 3;

/// Fewest days those activities must span, so a few bad sessions close together, as at a high
/// training frequency, don't count as a stall.
const STALL_DAYS: u32 = 14;

/// Latest activities fetched per exercise, enough to span `STALL_DAYS` training it daily.
const STALL_LOOKBACK: u8 = 15;

/// A loaded set with a rep target, as `(weight in tenths of a kg, reps, target reps)`.
type DeloadSet = (u16, u16, u16);

/// Pending deload suggestions for the already loaded `exercises`, by key: those that missed the
/// rep target in some set of every one of their latest activities, at least `STALL_ACTIVITIES`
/// spanning at least `STALL_DAYS`, without doing more reps in the latest than in the oldest, all at
/// the highest weight programmed for them. Exercises with progression disabled, unloaded sets,
/// those with no target, and dismissed suggestions are left out. Takes two queries whatever the
/// number of exercises.
pub(super) async fn deload_suggestions_for<'a>(
    conn: &Connection,
    exercises: impl IntoIterator<Item = &'a Exercise>,
) -> rusqlite_orm::errors::Result<HashMap<(u16, u16), ProgressionSuggestion>> {
    let exercises: HashMap<(u16, u16), &Exercise> = exercises
        .into_iter()
        .filter(|e| e.progression)
        .map(|e| ((e.category, e.id), e))
        .collect();
    if exercises.is_empty() {
        return Ok(HashMap::new());
    }

    // Latest activities of each exercise and their loaded sets with a target
    let keys: HashSet<(u16, u16)> = exercises.keys().copied().collect();
    let mut latest: HashMap<(u16, u16), HashMap<u32, Vec<DeloadSet>>> = HashMap::new();
    for step in ActivityStep::get_latest_exercise_sets(conn, &keys, STALL_LOOKBACK).await? {
        // Only exercise steps of the given keys come back, so both ids are set
        let (Some(ex_cat), Some(ex_id)) = (step.ex_cat, step.ex_id) else {
            continue;
        };
        let Some(reps_ref) = step.reps_ref else {
            continue;
        };
        let weight = step.weight.unwrap_or_default();
        if weight == 0 {
            continue;
        }

        latest
            .entry((ex_cat, ex_id))
            .or_default()
            .entry(step.activity)
            .or_default()
            .push((weight, step.reps.unwrap_or_default(), reps_ref));
    }

    // Stalled when every activity of the window missed the target in some set and the reps didn't
    // grow over them: missing it by less each time is progress. A suggestion dismissed on the
    // latest activity stays hidden until a newer one
    let total_reps =
        |sets: &[DeloadSet]| -> u32 { sets.iter().map(|&(_, reps, _)| u32::from(reps)).sum() };
    let candidates: HashMap<(u16, u16), Vec<&[DeloadSet]>> = latest
        .iter()
        .filter_map(|(key, activities)| {
            let exercise = exercises.get(key)?;
            let (latest_activity, window) = stall_window(activities)?;
            let stalled = exercise.dismissed_progression != Some(latest_activity)
                && !window
                    .iter()
                    .any(|sets| sets.iter().all(|&(_, reps, reps_ref)| reps >= reps_ref))
                && total_reps(window.first()?) <= total_reps(window.last()?);
            stalled.then_some((*key, window))
        })
        .collect();

    if candidates.is_empty() {
        return Ok(HashMap::new());
    }

    // Highest load programmed for each exercise, in one query whatever their number
    let mut programmed: HashMap<(u16, u16), (u16, u16)> = HashMap::new();
    for (key, weight, reps) in WorkoutStep::get_programmed_loads(conn, &keys).await? {
        let highest = programmed.entry(key).or_insert((weight, reps));
        *highest = (*highest).max((weight, reps));
    }

    // Only stalls at the programmed weight: once lowered, the old sets no longer match it
    Ok(candidates
        .into_iter()
        .filter_map(|(key, window)| {
            let programmed = programmed.get(&key)?;
            if window
                .iter()
                .copied()
                .flatten()
                .any(|&(weight, _, _)| weight != programmed.0)
            {
                return None;
            }
            deload_suggestion_for_exercise(exercises.get(&key)?, programmed)
                .map(|suggestion| (key, suggestion))
        })
        .collect())
}

/// Latest activity of an exercise and the sets of the activities that tell whether it stalled,
/// newest first: the fewest latest ones that are at least `STALL_ACTIVITIES` and span at least
/// `STALL_DAYS`. `None` when its history is shorter than that.
fn stall_window(activities: &HashMap<u32, Vec<DeloadSet>>) -> Option<(u32, Vec<&[DeloadSet]>)> {
    let mut dates: Vec<u32> = activities.keys().copied().collect();
    dates.sort_unstable_by(|a, b| b.cmp(a));
    let &latest = dates.first()?;

    let len = 1 + dates.iter().enumerate().position(|(idx, &date)| {
        idx + 1 >= STALL_ACTIVITIES && latest - date >= STALL_DAYS * 24 * 60 * 60
    })?;
    Some((
        latest,
        dates[..len]
            .iter()
            .map(|date| activities[date].as_slice())
            .collect(),
    ))
}

/// Share of the weight a deload takes off, as a percentage.
const DELOAD_PERCENT: u16 = 10;

/// Weight a deload takes off `weight`: `DELOAD_PERCENT` of it rounded to a whole number of
/// `increment`s, so the result stays loadable, and never less than one increment.
pub(crate) fn deload_drop(weight: u16, increment: u16) -> u16 {
    let share = u32::from(weight) * u32::from(DELOAD_PERCENT) / 100;
    if increment == 0 {
        return share as u16;
    }
    let increment = u32::from(increment);
    let increments = ((share + increment / 2) / increment).max(1);
    u16::try_from(increments * increment).unwrap_or(u16::MAX)
}

/// Load to go back to when `exercise` stalls at the `programmed` one: `deload_drop` lighter, at
/// the bottom of its rep range. `None` when that is no lighter than what is programmed.
fn deload_suggestion_for_exercise(
    exercise: &Exercise,
    programmed: &(u16, u16),
) -> Option<ProgressionSuggestion> {
    let &bottom = rep_range(exercise).first()?;
    let weight = programmed
        .0
        .saturating_sub(deload_drop(programmed.0, exercise.weight));
    let reps = if exercise.unilateral {
        bottom * 2
    } else {
        bottom
    };

    ((weight, reps) < *programmed).then_some(ProgressionSuggestion {
        weight,
        reps,
        stall: true,
    })
}
