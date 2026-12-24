use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;
pub mod commands;
pub mod helpers;

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

use chrono::Local;
use rusqlite_orm::{database::DatabasePool, errors::DatabaseError};
use tauri_plugin_log::log::info;

use crate::utils::weight::to_kg;
use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        exercise::Exercise,
        user::WeightUnit,
        workout::Workout,
        workout_device::{DeviceStatus, WorkoutDevice},
        workout_planning::WorkoutPlanning,
        workout_planning_deleted::WorkoutPlanningDeleted,
        workout_step::{WorkoutStep, current_one_rms},
    },
    dto::{
        equipment::LoadingIssue,
        notifications::{NotificationDefinition, NotificationKind},
        workouts::{PercentLoadBase, WorkoutDetails, WorkoutListItem, WorkoutPlanListItem},
    },
    fit::writer::{FitWriter, ToFitMessages},
    logic::{
        exercises::helpers::progressions::progression_suggestions,
        fit_settings,
        garmin::helpers::{
            connect::{
                plans::{
                    delete_pending_plans_from_connect, delete_plan_from_connect,
                    push_plan_to_connect,
                },
                workouts::{
                    delete_pending_workouts_from_connect, purge_deleted_workouts,
                    send_enabled_workout_to_connect_devices, sync_workouts_connect,
                },
            },
            mtp::{
                pending::{delete_pending_from_connected, push_pending_to_usb},
                schedule::send_schedule_to_connected,
            },
        },
        report_error, safe_file_name, settings_language,
        workouts::helpers::{
            delete::apply_delete_workout,
            import::{notify_workout_import, parse_workout_files, store_imported_workouts},
            loading_issues::{unloadable_workouts, unsaved_loading_issues, warmup_loads},
            plate_notes::{refresh_loads, refresh_plate_notes, refresh_workout_plate_notes},
            queries::{planned_workouts, workout_details, workout_list},
            sync::spawn_workout_sync,
        },
    },
    utils::events::ProgressionsAvailable,
    utils::notifications::show_notification,
    utils::{
        constants,
        time::{now, today_local_midnight},
        translations::{Languages, translate, translate_and_replace},
    },
};

/// Returns activities grouped/aggregated by workout name (count, average time, latest date), sorted by name.
pub async fn get_workout_list(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<WorkoutListItem>, String> {
    info!("Getting workouts list...");
    pool.run_in_connection(async move |conn| Ok(workout_list(conn).await?))
        .await
        .inspect(|l| info!("Retreived {} workouts", l.len()))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_workout_list",
                "Error getting workouts list",
            )
        })
}

/// Returns the workout `id` with every activity following it and its per-activity volume.
pub async fn get_workout_details(
    pool: &DatabasePool,
    settings: &SettingsLock,
    id: u16,
) -> Result<WorkoutDetails, String> {
    pool.run_in_connection(async move |conn| Ok(workout_details(conn, id).await?))
        .await
        .inspect(|l| info!("Found details for workout {}", l.name))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_workout_details",
                "Error getting workout details",
            )
        })
}

/// Enables or disables `workout`, then delivers the queued workouts to the plugged in devices
/// (and an enabled one to the Connect devices waiting for it) or deletes the disabled ones.
pub async fn set_workout_status(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    workout: u16,
    status: bool,
) -> Result<(), String> {
    let changed = pool
        .run_in_transaction(async move |tx| {
            Workout::set_enabled(tx, workout, status).await?;
            // Those of disabled workouts aren't kept up to date
            Ok(refresh_plate_notes(tx, Vec::new()).await?)
        })
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_workout_save",
                "Error updating status of workout",
            )
        })?;

    if status {
        sync_workouts_connect(pool, settings, connect, &changed).await;
        push_pending_to_usb(pool, settings, mtp).await;
        send_enabled_workout_to_connect_devices(pool, settings, connect, workout).await;
    } else {
        delete_pending_from_connected(pool, settings, mtp).await;
    }

    Ok(())
}

pub async fn set_workout_progression<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    workout: u16,
    value: bool,
) -> Result<(), String> {
    let res = pool
        .run_in_transaction(async move |tx| {
            Workout::set_progression(tx, workout, value).await?;
            // Committed with the change, so the upload is retried if the background one never runs
            WorkoutDevice::set_connect_status(tx, &[workout], DeviceStatus::PendingUpload).await?;
            Ok(!progression_suggestions(tx).await?.is_empty())
        })
        .await;

    match res {
        Ok(any_progression) => {
            info!("Updated progression flag for workout {workout}");
            let _ = ProgressionsAvailable(any_progression).emit(app);
            // The inherited exercise notes change with the flag
            spawn_workout_sync(pool, settings, connect, mtp, vec![workout], true);
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_workout_save",
            "Error updating progression flag for workout",
        )),
    }
}

/// Generates again the automatic notes of `workout`, sends it in the background if they change and
/// notifies whether they did, or that some can't be loaded.
pub async fn recalculate_workout_notes(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    workout: u16,
) -> Result<(), String> {
    let (changed, issues) = pool
        .run_in_transaction(async move |tx| Ok(refresh_workout_plate_notes(tx, workout).await?))
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_workout_save",
                "Error recalculating the notes of the workout",
            )
        })?;
    info!("Recalculated the notes of workout {workout}, changed: {changed}");

    let lang = settings_language(settings);
    let body = if issues {
        "recalculate_notes_issues"
    } else if changed {
        "ok_recalculate_notes"
    } else {
        "recalculate_notes_unchanged"
    };
    show_notification(NotificationDefinition {
        title: translate("recalculate_notes", lang),
        body: translate(body, lang),
        kind: NotificationKind::Temporal,
    });
    if changed {
        spawn_workout_sync(pool, settings, connect, mtp, vec![workout], true);
    }
    Ok(())
}

/// Reads the workouts in the `.fit` files at `files` and stores them as new ones, then uploads them
/// to Connect in the background. Returns how many were imported; the rest are notified one by one.
pub async fn import_workouts(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    files: Vec<PathBuf>,
) -> Result<usize, String> {
    if files.is_empty() {
        return Ok(0);
    }
    let lang = settings_language(settings);
    let parsed = tokio::task::spawn_blocking(move || parse_workout_files(files))
        .await
        .expect("FIT parsing task panicked");

    let (imported, changed) = pool
        .run_in_transaction(async move |tx| {
            let imported = store_imported_workouts(tx, parsed, lang).await?;
            let changed = refresh_plate_notes(tx, imported.workouts.clone()).await?;
            Ok((imported, changed))
        })
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_import_workouts",
                "Error importing workouts",
            )
        })?;

    notify_workout_import(&imported, lang);
    let count = imported.workouts.len();
    if count > 0 {
        spawn_workout_sync(pool, settings, connect, mtp, changed, false);
    }
    Ok(count)
}

/// Encodes `obj` as a FIT file at `path`, off the async runtime.
async fn write_fit<T: ToFitMessages + Send + 'static>(
    obj: T,
    path: PathBuf,
    lang: Languages,
    weight_unit: WeightUnit,
) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        FitWriter::from(&obj)
            .write(path, lang, weight_unit)
            .map_err(|e| e.to_string())
    })
    .await
    .expect("FIT writing task panicked")
}

/// Where the planning is offered to be saved as a FIT file, named after today in the home dir.
pub fn default_planning_file(settings: &SettingsLock) -> PathBuf {
    constants::HOME_DIR.join(format!(
        "{} {}.fit",
        Local::now().format("%Y-%m-%d"),
        translate("planning", settings_language(settings))
    ))
}

/// Writes the plans from today on not done yet as a FIT schedule file at `file` and notifies the
/// path. Plans of workouts without a Connect creation time can't be in a schedule: they are left
/// out, telling how many, and without any other the export fails.
pub async fn export_planning(
    pool: &DatabasePool,
    settings: &SettingsLock,
    file: PathBuf,
) -> Result<(), String> {
    let error = |e: String| {
        report_error(
            e,
            settings,
            "error_planning_export",
            "Error exporting planning",
        )
    };

    let (lang, weight_unit) = fit_settings(settings);
    let from = today_local_midnight()
        .ok_or_else(|| error("Could not compute the start of today".to_string()))?;
    let plans = pool
        .run_in_connection(async move |conn| {
            Ok(WorkoutPlanning::get_between(conn, from, u32::MAX).await?)
        })
        .await
        .map_err(|e| error(e.to_string()))?;

    let (plans, left_out): (Vec<_>, Vec<_>) = plans
        .into_iter()
        .filter(|p| p.activity.is_none())
        .partition(|p| {
            p.workout_obj
                .as_ref()
                .is_some_and(|w| w.file_created().is_some())
        });
    if plans.is_empty() {
        let reason = if left_out.is_empty() {
            "no_planned_workouts"
        } else {
            "planning_needs_connect"
        };
        return Err(error(translate(reason, lang)));
    }

    write_fit(plans, file.clone(), lang, weight_unit)
        .await
        .map_err(error)?;

    let mut body = translate_and_replace("export_file_path", &[&file.display().to_string()], lang);
    if !left_out.is_empty() {
        body.push('\n');
        body.push_str(&translate_and_replace(
            "n_plans_left_out",
            &[&left_out.len().to_string()],
            lang,
        ));
    }
    show_notification(NotificationDefinition {
        title: translate("ok_planning_export", lang),
        body,
        kind: NotificationKind::Temporal,
    });
    Ok(())
}

/// Where `workout` is offered to be saved as a FIT file: `<name>.fit` in the home dir.
pub async fn default_workout_file(pool: &DatabasePool, workout: u16) -> PathBuf {
    // A failure surfaces when writing the file
    let name = pool
        .run_in_connection(async move |conn| Ok(Workout::get(conn, workout).await?))
        .await
        .ok()
        .flatten()
        .map(|w| safe_file_name(&w.name))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "workout".to_string());
    constants::HOME_DIR.join(format!("{name}.fit"))
}

/// Writes `workout` as a FIT file at `file` and notifies the path. Its steps keep just their own
/// notes, without the exercise ones sent to devices, so importing the file gives the same workout.
pub async fn export_workout(
    pool: &DatabasePool,
    settings: &SettingsLock,
    workout: u16,
    file: PathBuf,
) -> Result<(), String> {
    const ERROR_KEY: &str = "error_workout_export";
    const LOG_MSG: &str = "Error exporting workout";

    let (lang, weight_unit) = fit_settings(settings);
    let stored = pool
        .run_in_connection(async move |conn| Ok(Workout::get_with_steps(conn, workout).await?))
        .await
        .map_err(|e| report_error(e, settings, ERROR_KEY, LOG_MSG))?
        .ok_or_else(|| {
            let e = format!("Workout {workout} not found");
            report_error(e, settings, ERROR_KEY, LOG_MSG)
        })?;

    write_fit(stored, file.clone(), lang, weight_unit)
        .await
        .map_err(|e| report_error(e, settings, ERROR_KEY, LOG_MSG))?;

    show_notification(NotificationDefinition {
        title: translate("ok_workout_export", lang),
        body: translate_and_replace("export_file_path", &[&file.display().to_string()], lang),
        kind: NotificationKind::Temporal,
    });
    Ok(())
}

pub async fn save_workout(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    edit: bool,
    workout: Workout,
) -> Result<(), String> {
    let name = workout.name.clone();
    let lang = settings_language(settings);

    // Names are unique: a clear message instead of the constraint error
    let lookup = name.clone();
    let owner = pool
        .run_in_connection(async move |conn| Ok(Workout::get_id(conn, &lookup).await?))
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_workout_save",
                "Error checking workout name",
            )
        })?;
    if owner.is_some_and(|owner| !edit || owner != workout.id) {
        return Err(report_error(
            translate_and_replace("workout_name_taken", &[&name], lang),
            settings,
            "error_workout_save",
            "Workout name already taken",
        ));
    }

    let res = pool
        .run_in_transaction(async move |tx| {
            let id = Workout::store(tx, &workout, edit).await?;
            // Percentage loads are resolved here: whatever weight the step came with is replaced
            let exercises: HashSet<(u16, u16)> = workout
                .steps
                .iter()
                .filter(|s| s.one_rm_pct.is_some())
                .filter_map(|s| s.ex_cat.zip(s.ex_id))
                .collect();
            let mut workouts = refresh_loads(tx, Some(&exercises)).await?;
            if !workouts.contains(&id) {
                workouts.push(id);
            }
            // Committed with the change, so the upload is retried if the background one never runs
            WorkoutDevice::set_connect_status(tx, &workouts, DeviceStatus::PendingUpload).await?;
            Ok(workouts)
        })
        .await;

    match res {
        Ok(workouts) => {
            info!("Workout '{}' saved succesfully", name);
            show_notification(NotificationDefinition {
                title: name,
                body: translate("ok_workout_save", lang),
                kind: NotificationKind::Temporal,
            });
            let push_usb = edit || workouts.len() > 1;
            spawn_workout_sync(pool, settings, connect, mtp, workouts, push_usb);
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_workout_save",
            "Error saving workout",
        )),
    }
}

/// Deletes `workout` with its plans, keeping its activities, then in the background removes it from the
/// plugged in devices and Connect. The rest of the devices, and Connect if it can't be reached, stay
/// queued. Does nothing if it was already deleted.
pub async fn delete_workout<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    workout: u16,
) -> Result<(), String> {
    let today = today_local_midnight().unwrap_or_default();
    let deleted = pool
        .run_in_transaction(async move |tx| Ok(apply_delete_workout(tx, workout, today).await?))
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_deleting_workout",
                "Error deleting workout",
            )
        })?;
    let Some(deleted) = deleted else {
        return Ok(());
    };

    info!("Deleted workout '{}'", deleted.name);
    show_notification(NotificationDefinition {
        title: deleted.name,
        body: translate("ok_delete_workout", settings_language(settings)),
        kind: NotificationKind::Temporal,
    });
    let _ = ProgressionsAvailable(deleted.any_progression).emit(app);

    let (pool, settings, connect, mtp) =
        (pool.clone(), settings.clone(), connect.clone(), mtp.clone());
    tauri::async_runtime::spawn(async move {
        delete_pending_from_connected(&pool, &settings, &mtp).await;
        if deleted.planned {
            send_schedule_to_connected(&pool, &settings, &mtp).await;
        }
        if connect.logged_user().is_none() {
            // Nothing else would, if it had no copies
            purge_deleted_workouts(&pool).await;
            return;
        }
        delete_pending_plans_from_connect(&pool, &connect).await;
        if let Err(e) = delete_pending_workouts_from_connect(&pool, &connect).await {
            report_error(
                e,
                &settings,
                "error_deleting_workout_connect",
                "Error deleting workout from Garmin Connect",
            );
        }
    });

    Ok(())
}

/// What can't be loaded with the gym equipment in a workout with those `steps`, stored or not, once
/// their percentage loads are resolved.
pub async fn get_loading_issues(
    pool: &DatabasePool,
    steps: Vec<WorkoutStep>,
) -> Result<Vec<LoadingIssue>, String> {
    pool.run_in_connection(async move |conn| Ok(unsaved_loading_issues(conn, steps.clone()).await?))
        .await
        .map_err(|e: DatabaseError| e.to_string())
}

/// The enabled workouts with something that can't be loaded with the gym equipment, by id.
pub async fn get_unloadable_workouts(pool: &DatabasePool) -> Result<Vec<u16>, String> {
    pool.run_in_connection(async |conn| Ok(unloadable_workouts(conn).await?))
        .await
        .map_err(|e: DatabaseError| e.to_string())
}

/// Loads, in kg, of the warm-ups of the exercise at each of `pcts` percent of its 1RM.
pub async fn get_warmup_loads(
    pool: &DatabasePool,
    category: u16,
    id: u16,
    pcts: Vec<u8>,
) -> Result<Vec<Option<f32>>, String> {
    pool.run_in_connection(async move |conn| {
        let loads = warmup_loads(conn, category, id, &pcts).await?;
        Ok(loads.into_iter().map(|load| load.map(to_kg)).collect())
    })
    .await
    .map_err(|e: DatabaseError| e.to_string())
}

/// Current estimated 1RM and weight increment of every exercise with recent loaded sets.
pub async fn get_percent_load_bases(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<PercentLoadBase>, String> {
    pool.run_in_connection(async move |conn| {
        let exercises: HashMap<(u16, u16), Exercise> = Exercise::get_all(conn)
            .await?
            .into_iter()
            .map(|e| ((e.category, e.id), e))
            .collect();
        let one_rms = current_one_rms(conn, None, &exercises, now()).await?;
        Ok(one_rms
            .into_iter()
            .map(|((ex_cat, ex_id), one_rm)| PercentLoadBase {
                ex_cat,
                ex_id,
                one_rm,
                increment: exercises
                    .get(&(ex_cat, ex_id))
                    .map_or(0.0, |e| to_kg(e.weight)),
            })
            .collect())
    })
    .await
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_workout_details",
            "Error getting the current 1RM estimates",
        )
    })
}

pub async fn get_planned_workouts(pool: &DatabasePool) -> Result<Vec<WorkoutPlanListItem>, String> {
    Ok(pool
        .run_in_connection(async |conn| Ok(planned_workouts(conn).await?))
        .await
        .unwrap_or_default())
}

/// Deletes a future plan not done yet, then in the background sends the new schedule to the
/// plugged in devices and removes the plan from Connect. Does nothing if it was already deleted.
pub async fn remove_planned_workout(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    date: u32,
    workout: u16,
) -> Result<(), String> {
    let deleted = pool
        .run_in_transaction(async move |tx| {
            let Some(entry) = WorkoutPlanning::get(tx, date, workout).await? else {
                return Ok(None);
            };
            // Kept as the record of what was planned: the UI offers no delete for these either
            if entry.activity.is_some()
                || today_local_midnight().is_some_and(|today| entry.date < today)
            {
                return Err("Past or done planned workouts can't be deleted".into());
            }
            entry.delete_by_id_in(tx).await?;
            // Queued first, so it's retried later if Connect can't be reached now
            if let Some(id) = &entry.connect_id {
                WorkoutPlanningDeleted::add(tx, id).await?;
            }
            Ok(Some(entry.connect_id))
        })
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_update_planning",
                "Error deleting planned workout",
            )
        })?;

    let Some(connect_id) = deleted else {
        return Ok(());
    };

    let (pool, settings, connect, mtp) =
        (pool.clone(), settings.clone(), connect.clone(), mtp.clone());
    tauri::async_runtime::spawn(async move {
        send_schedule_to_connected(&pool, &settings, &mtp).await;
        if let Some(id) = connect_id {
            delete_plan_from_connect(&pool, &settings, &connect, &id).await;
        }
    });

    Ok(())
}

/// Plans `workout` on each of `dates`, skipping the days that already have it, then in the
/// background pushes the new plans to Connect and sends the new schedule to the plugged in devices.
pub async fn add_planned_workout(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    dates: Vec<u32>,
    workout: u16,
) -> Result<(), String> {
    let res = pool
        .run_in_transaction(async move |tx| {
            let mut added = Vec::new();
            for date in dates {
                if WorkoutPlanning::insert_or_ignore(tx, date, workout).await? {
                    added.push(date);
                }
            }
            Ok(added)
        })
        .await;

    match res {
        Ok(added) if added.is_empty() => Ok(()),
        Ok(added) => {
            let (pool, settings, connect, mtp) =
                (pool.clone(), settings.clone(), connect.clone(), mtp.clone());
            tauri::async_runtime::spawn(async move {
                // Pushing them first can upload the workout, which gives it the Connect creation
                // time the schedule needs
                for date in added {
                    push_plan_to_connect(&pool, &settings, &connect, date, workout).await;
                }
                send_schedule_to_connected(&pool, &settings, &mtp).await;
            });
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_update_planning",
            "Error planning workout",
        )),
    }
}

/// Moves a plan not done yet from `date` to `new_date`, from today on, then in the background updates
/// Connect and the plugged in devices. A past plan stays on its day as the record of what was
/// missed, and the workout is planned again on `new_date`.
pub async fn reschedule_planned_workout(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    date: u32,
    workout: u16,
    new_date: u32,
) -> Result<(), String> {
    let old_connect_id = pool
        .run_in_transaction(async move |tx| {
            let today = today_local_midnight().unwrap_or_default();
            if new_date < today {
                return Err("Workouts can't be planned on past days".into());
            }
            let Some(entry) = WorkoutPlanning::get(tx, date, workout).await? else {
                return Err("The workout isn't planned on that day".into());
            };
            if entry.activity.is_some() {
                return Err("Done planned workouts can't be rescheduled".into());
            }
            if !WorkoutPlanning::insert_or_ignore(tx, new_date, workout).await? {
                return Err("The workout is already planned on the new day".into());
            }
            if entry.date < today {
                return Ok(None);
            }
            entry.delete_by_id_in(tx).await?;
            // Queued first, so it's retried later if Connect can't be reached now
            if let Some(id) = &entry.connect_id {
                WorkoutPlanningDeleted::add(tx, id).await?;
            }
            Ok(entry.connect_id)
        })
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_update_planning",
                "Error rescheduling planned workout",
            )
        })?;

    let (pool, settings, connect, mtp) =
        (pool.clone(), settings.clone(), connect.clone(), mtp.clone());
    tauri::async_runtime::spawn(async move {
        // Pushed first, as when adding a plan: it can upload the workout, which gives it the
        // Connect creation time the schedule needs
        push_plan_to_connect(&pool, &settings, &connect, new_date, workout).await;
        send_schedule_to_connected(&pool, &settings, &mtp).await;
        if let Some(id) = old_connect_id {
            delete_plan_from_connect(&pool, &settings, &connect, &id).await;
        }
    });

    Ok(())
}

pub async fn get_next_planned_workout(
    pool: &DatabasePool,
) -> Result<Option<WorkoutPlanListItem>, String> {
    pool.run_in_connection(async |conn| {
        Ok(WorkoutPlanning::get_next(conn, today_local_midnight()).await?)
    })
    .await
    .map_err(|e| e.to_string())
    .map(|w| w.map(|w| WorkoutPlanListItem::from(&w)))
}
