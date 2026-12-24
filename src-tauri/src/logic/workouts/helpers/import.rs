use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use rusqlite_orm::rusqlite::{Connection, Transaction};
use tauri_plugin_log::log::{info, warn};

use crate::{
    dao::{
        exercises::Exercise,
        workouts::{
            Workout,
            device::{DeviceStatus, WorkoutDevice},
        },
    },
    dto::notifications::{NotificationDefinition, NotificationKind},
    fit::{FitFile, parser::FitParser},
    utils::notifications::show_notification,
    utils::translations::{Languages, translate, translate_and_replace},
};

/// A `.fit` file, by name, with the workout in it or why it can't be read.
type ParsedWorkout = (String, Result<Workout, String>);

/// Outcome of `store_imported_workouts`.
#[derive(Default)]
pub(in crate::logic::workouts) struct ImportedWorkouts {
    /// Ids of the workouts stored.
    pub workouts: Vec<u16>,
    /// Names of the files left out, with the reason.
    pub failed: Vec<(String, String)>,
}

/// Reads and parses the workout of each file. Blocking work, to run outside the async runtime.
pub(in crate::logic::workouts) fn parse_workout_files(files: Vec<PathBuf>) -> Vec<ParsedWorkout> {
    files
        .iter()
        .map(|path| {
            info!("Parsing workout file {}", path.display());
            (file_name(path), parse_workout_file(path))
        })
        .collect()
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn parse_workout_file(path: &Path) -> Result<Workout, String> {
    let file = FitFile::read(path).map_err(|e| e.to_string())?;
    let mut workout =
        Workout::try_from(FitParser::from_fit_file(file)).map_err(|e| e.to_string())?;
    // As the editor does when saving
    workout.name = workout.name.trim().to_string();
    Ok(workout)
}

/// Stores each workout as a new one, pending for Connect, leaving out those that can't be.
pub(in crate::logic::workouts) async fn store_imported_workouts(
    tx: &Transaction<'_>,
    parsed: Vec<ParsedWorkout>,
    lang: Languages,
) -> rusqlite_orm::errors::Result<ImportedWorkouts> {
    let mut res = ImportedWorkouts::default();
    for (file, workout) in parsed {
        let workout = match workout {
            Ok(workout) => workout,
            Err(e) => {
                res.failed.push((file, e));
                continue;
            }
        };
        // Checked one by one, so two files with the same workout don't clash either
        if let Some(reason) = rejection(tx, &workout, lang).await? {
            res.failed.push((file, reason));
            continue;
        }
        res.workouts
            .push(Workout::store(tx, &workout, false).await?);
    }
    // Committed with the workouts, so the upload is retried if the background one never runs
    WorkoutDevice::set_connect_status(tx, &res.workouts, DeviceStatus::PendingUpload).await?;
    Ok(res)
}

/// Why `workout` can't be stored as a new one, `None` if it can.
async fn rejection(
    conn: &Connection,
    workout: &Workout,
    lang: Languages,
) -> rusqlite_orm::errors::Result<Option<String>> {
    if workout.name.is_empty() {
        return Ok(Some(translate("workout_without_name", lang)));
    }
    if workout.steps.is_empty() {
        return Ok(Some(translate("workout_without_steps", lang)));
    }
    if Workout::get_id(conn, &workout.name).await?.is_some() {
        return Ok(Some(translate_and_replace(
            "workout_name_taken",
            &[&workout.name],
            lang,
        )));
    }

    let keys: HashSet<(u16, u16)> = workout
        .steps
        .iter()
        .filter_map(|s| s.ex_cat.zip(s.ex_id))
        .collect();
    if Exercise::get_by_keys(conn, &keys).await?.len() < keys.len() {
        return Ok(Some(translate("workout_unknown_exercises", lang)));
    }
    Ok(None)
}

/// Tells the user how the import went: each file left out and how many workouts were added.
pub(in crate::logic::workouts) fn notify_workout_import(
    imported: &ImportedWorkouts,
    lang: Languages,
) {
    for (file, reason) in &imported.failed {
        warn!("Workout file {file} not imported: {reason}");
        show_notification(NotificationDefinition {
            title: file.clone(),
            body: translate_and_replace("error_import_workout_file", &[reason], lang),
            kind: NotificationKind::Persistant,
        });
    }
    if !imported.workouts.is_empty() {
        show_notification(NotificationDefinition {
            title: translate("ok_import_workouts", lang),
            body: translate_and_replace(
                "imported_n_workouts",
                &[&imported.workouts.len().to_string()],
                lang,
            ),
            kind: NotificationKind::Temporal,
        });
    }
}
