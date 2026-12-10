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

/// Latest activities of an exercise looked at to tell whether it stalled.
const DELOAD_ACTIVITIES_COUNT: u8 = 5;

/// A loaded set with a rep target, as `(weight in tenths of a kg, reps, target reps)`.
type DeloadSet = (u16, u16, u16);

/// Pending deload suggestions for the already loaded `exercises`, by key: those whose latest
/// `DELOAD_ACTIVITIES_COUNT` activities all missed the rep target in some set, at the highest
/// weight programmed for them, without the latest one doing more reps than the oldest. Exercises with progression disabled, unloaded sets, those with no
/// target, and dismissed suggestions are left out. Takes two queries whatever the number of
/// exercises.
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

    // Latest N activities of each exercise and their loaded sets with a target
    let keys: HashSet<(u16, u16)> = exercises.keys().copied().collect();
    let mut latest: HashMap<(u16, u16), HashMap<u32, Vec<DeloadSet>>> = HashMap::new();
    for step in ActivityStep::get_latest_exercise_sets(conn, &keys, DELOAD_ACTIVITIES_COUNT).await?
    {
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

    // Stalled when every activity missed the target in some set and the reps didn't grow over
    // them: missing it by less each time is progress. A suggestion dismissed on the latest
    // activity stays hidden until a newer one
    let total_reps =
        |sets: &[DeloadSet]| -> u32 { sets.iter().map(|&(_, reps, _)| u32::from(reps)).sum() };
    let candidates: HashMap<_, _> = latest
        .iter()
        .filter(|(key, activities)| {
            let (Some(exercise), Some(latest_activity), Some(oldest_activity)) = (
                exercises.get(*key),
                activities.keys().max(),
                activities.keys().min(),
            ) else {
                return false;
            };
            activities.len() as u8 >= DELOAD_ACTIVITIES_COUNT
                && exercise.dismissed_progression != Some(*latest_activity)
                && !activities
                    .values()
                    .any(|sets| sets.iter().all(|&(_, reps, reps_ref)| reps >= reps_ref))
                && total_reps(&activities[latest_activity])
                    <= total_reps(&activities[oldest_activity])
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
        .filter_map(|(key, activities)| {
            let programmed = programmed.get(key)?;
            if activities
                .values()
                .flatten()
                .any(|&(weight, _, _)| weight != programmed.0)
            {
                return None;
            }
            deload_suggestion_for_exercise(exercises.get(key)?, programmed)
                .map(|suggestion| (*key, suggestion))
        })
        .collect())
}

/// Load to go back to when `exercise` stalls at the `programmed` one: one weight increment less,
/// at the bottom of its rep range. `None` when that is no lighter than what is programmed.
fn deload_suggestion_for_exercise(
    exercise: &Exercise,
    programmed: &(u16, u16),
) -> Option<ProgressionSuggestion> {
    let &bottom = rep_range(exercise).first()?;
    let weight = programmed.0.saturating_sub(exercise.weight);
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
