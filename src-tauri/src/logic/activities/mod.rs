use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;
pub mod commands;
pub mod helpers;

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use chrono::{Local, TimeZone};
use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::info;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::activities::Activity,
    dto::{
        activities::{
            ActivityDetails, ActivityDraft, ActivityListItem, ActivityUpdate, HeatmapGrid,
            MuscleSets, NewActivity,
        },
        notifications::{NotificationDefinition, NotificationKind},
    },
    garmin::connect::ActivityEffort,
    logic::{
        activities::helpers::{
            create::{activity_draft, invalid_reason, store_new_activity, workout_draft},
            edit::{
                activity_file_name, apply_activity_effort, apply_activity_notes,
                apply_activity_sets, apply_delete_activity, apply_hide_stats,
                retrieve_activity_connect_id, write_activity_fit,
            },
            import::{import_file_paths, notify_new_prs, notify_progression_available},
            queries::{
                fetch_activities, fetch_activities_details, fetch_activity_details, heatmap_data,
                muscle_sets,
            },
        },
        fit_settings,
        garmin::helpers::{
            connect::activities::{sync_activity_edits_connect, sync_activity_effort},
            mtp::pending::push_pending_to_usb,
        },
        report_error, settings_language,
        workouts::helpers::sync::spawn_workout_sync,
    },
    utils::events::ProgressionsAvailable,
    utils::notifications::show_notification,
    utils::{
        constants,
        translations::{translate, translate_and_replace},
    },
};

/// Returns every recorded activity, newest first.
pub async fn get_activities(
    pool: &DatabasePool,
    settings: &SettingsLock,
    limit: Option<i32>,
) -> Result<Vec<ActivityListItem>, String> {
    info!("Getting activities list...");
    pool.run_in_connection(async move |conn| {
        Ok(fetch_activities(conn, limit, None, None, None).await?)
    })
    .await
    .inspect(|l| info!("Retreived {} activities", l.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_activity_list",
            "Error getting activities list",
        )
    })
}

/// Returns full details for one activity (series grouped by exercise, heart rate, GPS, speeds,
/// device). Without a Connect id, it is looked up in the background.
pub async fn get_activity_details(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    timestamp: u32,
) -> Result<ActivityDetails, String> {
    info!(
        "Getting details for activity {}",
        Local
            .timestamp_opt(timestamp as i64, 0)
            .unwrap()
            .to_rfc3339()
    );

    let res = pool
        .run_in_connection(async move |conn| {
            Ok(fetch_activity_details(conn, timestamp, true, true).await?)
        })
        .await;

    match res {
        Ok(details) => {
            info!("Found details for activity {}", details.timestamp);
            if details.connect_id.is_none() {
                let (pool, connect) = (pool.clone(), connect.clone());
                tauri::async_runtime::spawn(async move {
                    retrieve_activity_connect_id(&pool, &connect, details.timestamp).await;
                });
            }

            Ok(details)
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_activity_details",
            "Error getting activity details",
        )),
    }
}

/// Returns the activities at `timestamps`, in that order, with their sets but without samples nor
/// laps, which a comparison doesn't show.
pub async fn get_activities_to_compare(
    pool: &DatabasePool,
    settings: &SettingsLock,
    timestamps: Vec<u32>,
) -> Result<Vec<ActivityDetails>, String> {
    info!("Getting activities {timestamps:?} to compare");
    pool.run_in_connection(async move |conn| {
        Ok(fetch_activities_details(conn, &timestamps, false, false).await?)
    })
    .await
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_activity_details",
            "Error getting activities to compare",
        )
    })
}

/// Where the activity at `timestamp` is offered to be saved as a FIT file: `<date> <name>.fit` in
/// the home dir.
pub async fn default_activity_file(pool: &DatabasePool, timestamp: u32) -> PathBuf {
    // Without a name the file is just named after the date; a failure surfaces when writing the file
    let name = pool
        .run_in_connection(async move |conn| Ok(Activity::get_name(conn, timestamp).await?))
        .await
        .ok()
        .flatten()
        .unwrap_or_default();
    constants::HOME_DIR.join(activity_file_name(timestamp, &name))
}

/// Writes the activity at `timestamp` as a FIT file at `file` and notifies the path.
pub async fn download_activity(
    pool: &DatabasePool,
    settings: &SettingsLock,
    timestamp: u32,
    file: &Path,
) -> Result<(), String> {
    let (lang, weight_unit) = fit_settings(settings);

    match write_activity_fit(pool, timestamp, file.to_path_buf(), lang, weight_unit).await {
        Ok(()) => {
            show_notification(NotificationDefinition {
                title: translate("ok_activity_download", lang),
                body: translate_and_replace(
                    "export_file_path",
                    &[&file.display().to_string()],
                    lang,
                ),
                kind: NotificationKind::Temporal,
            });
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_activity_download",
            "Error downloading activity",
        )),
    }
}

/// What to register an activity by hand from the workout `workout` starts from.
pub async fn get_workout_draft(
    pool: &DatabasePool,
    settings: &SettingsLock,
    workout: u16,
) -> Result<ActivityDraft, String> {
    pool.run_in_connection(async move |conn| Ok(workout_draft(conn, workout).await?))
        .await
        .map_err(|e| e.to_string())
        .and_then(|draft| draft.ok_or_else(|| format!("Workout {workout} not found")))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_workout_details",
                "Error getting the draft of a workout",
            )
        })
}

/// What to register an activity by hand from the one at `timestamp` starts from.
pub async fn get_activity_draft(
    pool: &DatabasePool,
    settings: &SettingsLock,
    timestamp: u32,
) -> Result<ActivityDraft, String> {
    pool.run_in_connection(async move |conn| Ok(activity_draft(conn, timestamp).await?))
        .await
        .map_err(|e| e.to_string())
        .and_then(|draft| draft.ok_or_else(|| format!("Activity {timestamp} not found")))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_activity_details",
                "Error getting the draft of an activity",
            )
        })
}

/// Stores a strength activity registered by hand, only in the app, and recomputes the records,
/// percentage loads and progression suggestions of its exercises. Emits `progressions_available`
/// and syncs the workouts whose loads changed.
pub async fn create_activity<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    activity: NewActivity,
) -> Result<(), String> {
    info!("Creating activity {}...", activity.timestamp);
    let lang = settings_language(settings);
    let res = match invalid_reason(&activity, Local::now().timestamp()) {
        Some(reason) => Err(translate(reason, lang)),
        None => pool
            .run_in_transaction(async move |tx| Ok(store_new_activity(tx, activity).await?))
            .await
            .map_err(|e| e.to_string())
            .and_then(|stats| stats.ok_or_else(|| translate("new_activity_exists", lang))),
    };
    let stats = res.map_err(|e| {
        report_error(
            e,
            settings,
            "error_create_activity",
            "Error creating activity",
        )
    })?;

    show_notification(NotificationDefinition {
        title: translate("ok_create_activity", lang),
        body: String::new(),
        kind: NotificationKind::Temporal,
    });
    if stats.new_prs {
        notify_new_prs(lang);
    }
    if stats.progression {
        notify_progression_available(lang);
    }
    let _ = ProgressionsAvailable(stats.any_progression).emit(app);
    spawn_workout_sync(pool, settings, connect, mtp, stats.refreshed_workouts, true);
    Ok(())
}

/// Applies user edits to the reps/weight/exercise of the series of an activity and recomputes
/// personal records. The edited activity is queued for Connect (if linked) and for the USB device
/// that recorded it (a regenerated `.fit` file), and sent right away to those reachable; the rest
/// get it on the next login or plug.
pub async fn save_activity_sets<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    details: ActivityUpdate,
) -> Result<(), String> {
    info!(
        "Saving sets of activity {}...",
        Local
            .timestamp_opt(details.timestamp as i64, 0)
            .unwrap()
            .to_rfc3339()
    );
    let lang = settings_language(settings);
    let timestamp = details.timestamp;

    let res = pool
        .run_in_transaction(async move |tx| Ok(apply_activity_sets(tx, &details).await?))
        .await;

    match res {
        Ok(changes) => {
            info!("Activity updated succesfully");
            let queued = changes.queued;
            show_notification(NotificationDefinition {
                title: translate("ok_update_activity", lang),
                body: String::new(),
                kind: NotificationKind::Temporal,
            });

            if changes.new_prs {
                notify_new_prs(lang);
            }
            if changes.newly_suggested {
                notify_progression_available(lang);
            }
            let _ = ProgressionsAvailable(changes.any_progression).emit(app);

            spawn_workout_sync(
                pool,
                settings,
                connect,
                mtp,
                changes.refreshed_workouts,
                true,
            );

            if queued {
                let (pool, settings, connect, mtp) =
                    (pool.clone(), settings.clone(), connect.clone(), mtp.clone());
                tauri::async_runtime::spawn(async move {
                    sync_activity_edits_connect(&pool, &connect, timestamp).await;
                    push_pending_to_usb(&pool, &settings, &mtp).await;
                });
            }

            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_update_activity",
            "Error updating activity",
        )),
    }
}

/// Stores the notes of the activity at `timestamp` (blank ones clear them). When they change, the
/// activity is queued and sent like an edit of its sets.
pub async fn save_activity_notes(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    timestamp: u32,
    notes: Option<String>,
) -> Result<(), String> {
    info!("Saving notes of activity {timestamp}...");
    let changed = pool
        .run_in_transaction(async move |tx| {
            Ok(apply_activity_notes(tx, timestamp, notes.as_deref()).await?)
        })
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_update_activity",
                "Error updating activity notes",
            )
        })?;

    show_notification(NotificationDefinition {
        title: translate("ok_update_activity", settings_language(settings)),
        body: String::new(),
        kind: NotificationKind::Temporal,
    });

    if changed {
        let (pool, settings, connect, mtp) =
            (pool.clone(), settings.clone(), connect.clone(), mtp.clone());
        tauri::async_runtime::spawn(async move {
            sync_activity_edits_connect(&pool, &connect, timestamp).await;
            push_pending_to_usb(&pool, &settings, &mtp).await;
        });
    }
    Ok(())
}

/// Stores the perceived effort (1-10, `None` clears it) of the activity at `timestamp`.
pub async fn set_activity_rpe(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    settings: &SettingsLock,
    timestamp: u32,
    rpe: Option<u8>,
) -> Result<(), String> {
    info!("Setting RPE {rpe:?} on activity {timestamp}");
    let effort = ActivityEffort::Rpe(rpe);
    let available = connect.is_available();
    let res = pool
        .run_in_connection(async move |conn| {
            Ok(apply_activity_effort(conn, timestamp, effort, available).await?)
        })
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_update_activity",
                "Error updating activity RPE",
            )
        });

    if res == Ok(true) {
        let pool = pool.clone();
        let connect = connect.clone();
        tauri::async_runtime::spawn(async move {
            sync_activity_effort(&pool, &connect, timestamp, effort).await;
        });
    }

    res.map(|_| ())
}

/// Sets whether the activity at `timestamp` is left out of the strength stats, recomputing the
/// records, percentage loads and progression suggestions of its exercises. Emits
/// `progressions_available` and syncs the workouts whose loads changed.
pub async fn set_activity_hide_stats<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    timestamp: u32,
    hide: bool,
) -> Result<(), String> {
    info!("Setting hide stats {hide} on activity {timestamp}");
    let applied = pool
        .run_in_transaction(async move |tx| Ok(apply_hide_stats(tx, timestamp, hide).await?))
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_update_activity",
                "Error updating activity hide stats",
            )
        })?;

    if let Some(applied) = applied {
        let _ = ProgressionsAvailable(applied.any_progression).emit(app);
        spawn_workout_sync(
            pool,
            settings,
            connect,
            mtp,
            applied.refreshed_workouts,
            true,
        );
    }
    Ok(())
}

/// Deletes the activity at `timestamp`, first from Connect when a user is logged in, so a later
/// Connect import doesn't bring it back, then from the database, recomputing records, percentage
/// loads and progression suggestions of its exercises. Nothing is deleted if Connect fails.
pub async fn delete_activity<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    timestamp: u32,
) -> Result<(), String> {
    info!("Deleting activity {timestamp}");
    let res: Result<_, String> = async {
        if connect.logged_user().is_some() {
            let stored = pool
                .run_in_connection(async move |conn| {
                    Ok(Activity::get_connect_id(conn, timestamp).await?)
                })
                .await
                .map_err(|e| e.to_string())?;
            // Not linked yet when Connect didn't have it on import
            let connect_id = match stored {
                Some(id) => Some(id),
                None => connect
                    .find_connect_activity(timestamp)
                    .await
                    .map_err(|e| e.to_string())?,
            };
            if let Some(id) = connect_id {
                connect
                    .delete_activity(id)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }

        pool.run_in_transaction(async move |tx| Ok(apply_delete_activity(tx, timestamp).await?))
            .await
            .map_err(|e| e.to_string())
    }
    .await;

    let applied = res.map_err(|e| {
        report_error(
            e,
            settings,
            "error_deleting_activity",
            "Error deleting activity",
        )
    })?;

    show_notification(NotificationDefinition {
        title: translate("ok_delete_activity", settings_language(settings)),
        body: String::new(),
        kind: NotificationKind::Temporal,
    });
    if let Some(applied) = applied {
        let _ = ProgressionsAvailable(applied.any_progression).emit(app);
        spawn_workout_sync(
            pool,
            settings,
            connect,
            mtp,
            applied.refreshed_workouts,
            true,
        );
    }
    Ok(())
}

/// Sets whether the activity at `timestamp` is left out of the progression report.
pub async fn set_activity_hide_report(
    pool: &DatabasePool,
    settings: &SettingsLock,
    timestamp: u32,
    hide: bool,
) -> Result<(), String> {
    info!("Setting hide report {hide} on activity {timestamp}");
    pool.run_in_connection(async move |conn| {
        Ok(Activity::set_hide_report(conn, timestamp, hide).await?)
    })
    .await
    .map(|_| ())
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_update_activity",
            "Error updating activity hide report",
        )
    })
}

/// Stores the feeling (0-4, `None` clears it) of the activity at `timestamp`.
pub async fn set_activity_feeling(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    settings: &SettingsLock,
    timestamp: u32,
    feeling: Option<u8>,
) -> Result<(), String> {
    info!("Setting feeling {feeling:?} on activity {timestamp}");
    let effort = ActivityEffort::Feeling(feeling);
    let available = connect.is_available();
    let res = pool
        .run_in_connection(async move |conn| {
            Ok(apply_activity_effort(conn, timestamp, effort, available).await?)
        })
        .await
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_update_activity",
                "Error updating activity feeling",
            )
        });

    if res == Ok(true) {
        let pool = pool.clone();
        let connect = connect.clone();
        tauri::async_runtime::spawn(async move {
            sync_activity_effort(&pool, &connect, timestamp, effort).await;
        });
    }

    res.map(|_| ())
}

/// Imports the `.fit` files at `files` as activities; returns the number of activities imported.
pub async fn import_from_files<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    files: Vec<PathBuf>,
) -> Result<usize, String> {
    if files.is_empty() {
        return Ok(0);
    }
    import_file_paths(pool, settings, connect, mtp, app, files).await
}

pub async fn get_heatmap_data(pool: &DatabasePool) -> Result<HeatmapGrid, String> {
    heatmap_data(pool).await
}

pub async fn get_muscle_sets(
    pool: &DatabasePool,
    since: u32,
) -> Result<BTreeMap<String, MuscleSets>, String> {
    muscle_sets(pool, since).await
}
