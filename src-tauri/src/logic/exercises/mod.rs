pub mod commands;
pub mod helpers;

use std::collections::{HashMap, HashSet};

use rusqlite_orm::{database::DatabasePool, errors::DatabaseError};
use tauri_plugin_log::log::info;

use crate::utils::{translations::translate, weight::from_kg};
use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        exercise::Exercise, exercise_equipment::ExerciseEquipment, workout_device::WorkoutDevice,
        workout_step::WorkoutStep,
    },
    dto::{
        equipment::WorkoutLoadingIssues,
        exercises::{CatalogExercise, ExerciseDetails, ExerciseListItem, ProgressionSuggestion},
    },
    logic::{
        exercises::helpers::{
            progressions::{
                any_progression_suggestion, dismiss_progression, fetch_progression_status,
                fetch_progression_suggestion,
            },
            queries::{exercise_list, exercises_catalog, fetch_exercise_details},
        },
        report_error, settings_language,
        workouts::helpers::{
            loading_issues::suggestion_loading_issues,
            plate_notes::{refresh_loads, refresh_plate_notes},
            sync::spawn_workout_sync,
        },
    },
};

/// Returns the exercises with a personal record, annotated with it, plus those planned in some
/// workout step that have none yet.
pub async fn get_exercises(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<ExerciseListItem>, String> {
    info!("Getting exercises list...");
    pool.run_in_connection(async move |conn| Ok(exercise_list(conn).await?))
        .await
        .inspect(|l| info!("Retreived {} exercises", l.len()))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_exercise_list",
                "Error getting exercises list",
            )
        })
}

/// Returns the personal record and full per-activity set history for one exercise.
pub async fn get_exercise_details(
    pool: &DatabasePool,
    settings: &SettingsLock,
    category: u16,
    id: u16,
) -> Result<ExerciseDetails, String> {
    info!(
        "Getting details for exercise with category {} and id {}...",
        category, id
    );
    pool.run_in_connection(async move |conn| {
        let mut details = fetch_exercise_details(conn, category, id, None).await?;
        details.loading = ExerciseEquipment::get(conn, category, id)
            .await?
            .map(Into::into);
        Ok(details)
    })
    .await
    .inspect(|_| info!("Found details for exercise {} - {}", category, id))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_exercise_details",
            "Error getting exercise details",
        )
    })
}

pub async fn get_exercises_catalog(
    pool: &DatabasePool,
) -> Result<HashMap<u16, Vec<CatalogExercise>>, String> {
    pool.run_in_connection(async move |conn| Ok(exercises_catalog(conn).await?))
        .await
        .map_err(|e: DatabaseError| e.to_string())
}

pub async fn set_exercise_unilateral(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    category: u16,
    id: u16,
    value: bool,
) -> Result<(), String> {
    pool.run_in_transaction(async move |tx| {
        Exercise::set_unilateral(tx, category, id, value).await?;
        // Unilateral sets estimate the 1RM from half their reps, and use a single dumbbell
        let keys: HashSet<(u16, u16)> = [(category, id)].into();
        Ok(refresh_loads(tx, &keys).await?)
    })
    .await
    .map(|refreshed| spawn_workout_sync(pool, settings, connect, mtp, refreshed, true))
    .inspect(|_| info!("Updated unilateral flag for exercise"))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_updating_exercise",
            "Error updating unilateral flag for exercise",
        )
    })
}

pub async fn set_exercise_progression(
    pool: &DatabasePool,
    settings: &SettingsLock,
    category: u16,
    id: u16,
    value: bool,
) -> Result<(), String> {
    pool.run_in_connection(async move |conn| {
        Ok(Exercise::set_progression(conn, category, id, value).await?)
    })
    .await
    .inspect(|_| info!("Updated progression flag for exercise"))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_updating_exercise",
            "Error updating progression flag for exercise",
        )
    })
}

pub async fn set_exercise_auto_notes(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    category: u16,
    id: u16,
    value: bool,
) -> Result<(), String> {
    pool.run_in_transaction(async move |tx| {
        Exercise::set_auto_notes(tx, category, id, value).await?;
        Ok(refresh_plate_notes(tx, Vec::new()).await?)
    })
    .await
    .map(|changed| spawn_workout_sync(pool, settings, connect, mtp, changed, true))
    .inspect(|_| info!("Updated automatic notes flag for exercise"))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_updating_exercise",
            "Error updating automatic notes flag for exercise",
        )
    })
}

pub async fn set_exercise_progression_parameters(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    (category, id): (u16, u16),
    reps: &str,
    weight: f32,
) -> Result<(), String> {
    let reps = reps.to_string();
    pool.run_in_transaction(async move |tx| {
        Exercise::set_progression_parameters(tx, category, id, reps, from_kg(weight)).await?;
        // Percentage loads are rounded to the weight increment
        let keys: HashSet<(u16, u16)> = [(category, id)].into();
        Ok(refresh_loads(tx, &keys).await?)
    })
    .await
    .map(|refreshed| spawn_workout_sync(pool, settings, connect, mtp, refreshed, true))
    .inspect(|_| info!("Updated rep ranges for exercise"))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_updating_exercise",
            "Error updating rep ranges for exercise",
        )
    })
}

pub async fn get_progression_status(
    pool: &DatabasePool,
    category: u16,
    id: u16,
) -> Result<Option<ProgressionSuggestion>, String> {
    pool.run_in_connection(
        async move |conn| Ok(fetch_progression_status(conn, category, id).await?),
    )
    .await
    .map_err(|e: DatabaseError| e.to_string())
}

pub async fn get_progression_suggestion(
    pool: &DatabasePool,
    category: u16,
    id: u16,
) -> Result<Option<ProgressionSuggestion>, String> {
    pool.run_in_connection(async move |conn| {
        Ok(fetch_progression_suggestion(conn, category, id).await?)
    })
    .await
    .map_err(|e: DatabaseError| e.to_string())
}

/// What couldn't be loaded in each enabled workout after applying `suggestion` to the exercise.
pub async fn get_suggestion_loading_issues(
    pool: &DatabasePool,
    category: u16,
    id: u16,
    suggestion: ProgressionSuggestion,
) -> Result<Vec<WorkoutLoadingIssues>, String> {
    pool.run_in_connection(async move |conn| {
        Ok(suggestion_loading_issues(conn, category, id, &suggestion).await?)
    })
    .await
    .map_err(|e: DatabaseError| e.to_string())
}

pub async fn apply_progression_suggestion(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    category: u16,
    id: u16,
    suggestion: ProgressionSuggestion,
) -> Result<(), String> {
    let res = pool
        .run_in_transaction(async move |tx| {
            let (modified, workouts) = WorkoutStep::apply_progression(
                tx,
                category,
                id,
                suggestion.weight,
                suggestion.reps,
                suggestion.stall,
            )
            .await?;
            // Committed with the change, so the upload is retried if the background one never runs
            WorkoutDevice::set_connect_pending(tx, &workouts, true).await?;
            Ok((modified, refresh_plate_notes(tx, workouts).await?))
        })
        .await
        .map_err(|e| e.to_string());

    match res {
        Ok((modified, workouts)) => {
            info!("Applied suggested progression");
            spawn_workout_sync(pool, settings, connect, mtp, workouts, modified);
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_applying_progression",
            "Error applying progression",
        )),
    }
}

/// Sets the current progression of the exercise, the highest load programmed for it, to `weight` (in
/// kg) x `reps`, as accepting a suggestion would: a heavier load raises the steps programmed below it, and
/// a lighter one lowers those above it, as a deload. The affected workouts get their notes
/// refreshed and are synced in the background. Fails if no enabled workout with progression
/// programs the exercise.
#[allow(clippy::too_many_arguments)]
pub async fn set_progression_status(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    category: u16,
    id: u16,
    weight: f32,
    reps: u16,
) -> Result<(), String> {
    let error = |e: String| {
        report_error(
            e,
            settings,
            "error_applying_progression",
            "Error setting progression",
        )
    };
    let lang = settings_language(settings);
    if reps == 0 {
        return Err(error(translate("progression_reps_invalid", lang)));
    }
    // Crosses the IPC in kg, as the status it edits
    let weight = from_kg(weight);

    let res = pool
        .run_in_transaction(async move |tx| {
            let Some(current) = WorkoutStep::get_highest_load(tx, category, id).await? else {
                return Ok(None);
            };
            if current == (weight, reps) {
                return Ok(Some((false, Vec::new())));
            }
            let deload = (weight, reps) < current;
            let (modified, workouts) =
                WorkoutStep::apply_progression(tx, category, id, weight, reps, deload).await?;
            // Committed with the change, so the upload is retried if the background one never runs
            WorkoutDevice::set_connect_pending(tx, &workouts, true).await?;
            Ok(Some((modified, refresh_plate_notes(tx, workouts).await?)))
        })
        .await
        .map_err(|e| error(e.to_string()))?;

    let Some((modified, workouts)) = res else {
        return Err(error(translate("progression_not_programmed", lang)));
    };
    info!("Set the progression of exercise {category} - {id} to {reps} x {weight}");
    if !workouts.is_empty() {
        spawn_workout_sync(pool, settings, connect, mtp, workouts, modified);
    }
    Ok(())
}

pub async fn dismiss_progression_suggestion(
    pool: &DatabasePool,
    settings: &SettingsLock,
    category: u16,
    id: u16,
) -> Result<(), String> {
    pool.run_in_connection(async move |conn| Ok(dismiss_progression(conn, category, id).await?))
        .await
        .inspect(|_| info!("Dismissed progression suggestion"))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_dismissing_progression",
                "Error dismissing progression suggestion",
            )
        })
}

pub async fn save_exercise_notes(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    category: u16,
    id: u16,
    notes: &str,
) -> Result<(), String> {
    let notes = if notes.trim().is_empty() {
        None
    } else {
        Some(notes.trim().to_string())
    };

    let workouts = pool
        .run_in_transaction(async move |tx| {
            let workouts = Exercise::update_notes(tx, category, id, notes.clone()).await?;
            // Committed with the change, so the upload is retried if the background one never runs
            WorkoutDevice::set_connect_pending(tx, &workouts, true).await?;
            Ok(workouts)
        })
        .await
        .map_err(|e| e.to_string())?;

    spawn_workout_sync(pool, settings, connect, mtp, workouts, true);

    Ok(())
}

pub async fn available_any_progression_suggestions(pool: &DatabasePool) -> bool {
    pool.run_in_connection(async move |conn| Ok(any_progression_suggestion(conn).await?))
        .await
        .unwrap_or(false)
}
