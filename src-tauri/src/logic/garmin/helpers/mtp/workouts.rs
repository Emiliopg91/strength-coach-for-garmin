use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, Runtime};
use tauri_plugin_log::log::{error, info};
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    MtpLock, SettingsLock,
    dao::{
        workout::Workout,
        workout_device::{DeviceStatus, WorkoutDevice},
    },
    dto::notifications::{NotificationDefinition, NotificationKind},
    fit::{FitFile, parser::FitParser},
    logic::{
        fit_settings,
        garmin::helpers::{
            deliveries::{PUSH_LOCK, clear_workout_pending, finish_push},
            mtp::transfer::{
                delete_removed_workouts, delete_workouts_from_device, forget_previous_name,
                send_workouts_to_device,
            },
        },
        settings_language, store_pending_files,
        workouts::helpers::plate_notes::refresh_plate_notes,
    },
    utils::events::AddedWorkoutSteps,
    utils::notifications::show_notification,
    utils::{
        constants,
        translations::{Languages, translate},
    },
};

/// Uploads by USB to `device` the workouts queued while it was unplugged, removing each queue entry once sent.
pub(super) async fn push_pending_workouts(
    pool: &DatabasePool,
    settings: &SettingsLock,
    mtp: &MtpLock,
    serial: &str,
) {
    // Held for the whole run: a waiting caller re-reads the queue after this one has cleared it
    let _guard = PUSH_LOCK.lock().await;
    let serial = serial.to_string();
    let serial_q = serial.clone();

    let pending = match pool
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::get_by_status(conn, &serial_q, DeviceStatus::PendingUpload).await?)
        })
        .await
    {
        Ok(pending) => pending,
        Err(e) => {
            error!("Error fetching pending workouts for pushing to {serial}: {e}");
            return;
        }
    };
    if pending.is_empty() {
        return;
    }

    let (lang, weight_unit) = fit_settings(settings);
    let ids: Vec<u16> = pending.iter().map(|(id, _)| *id).collect();
    let outcomes = send_workouts_to_device(pool, mtp, lang, weight_unit, &ids, &serial).await;
    for ((id, workout), outcome) in pending.into_iter().zip(outcomes) {
        if let Err(e) = outcome {
            error!("Error pushing pending workout '{workout}' to {serial}: {e}");
            continue;
        }
        finish_push(pool, &workout, id, &serial, lang).await;
    }
}

/// Deletes from `device` the disabled and deleted workouts queued while it was disconnected, removing each queue entry once deleted.
pub(super) async fn delete_pending_workouts(
    pool: &DatabasePool,
    settings: &SettingsLock,
    mtp: &MtpLock,
    serial: &str,
) {
    // Held for the whole run: a waiting caller re-reads the queue after this one has cleared it
    let _guard = PUSH_LOCK.lock().await;
    let serial = serial.to_string();
    let lang = settings_language(settings);

    match delete_removed_workouts(pool, mtp, &serial).await {
        Ok(deleted) => {
            for workout in deleted {
                notify_workout_deleted(workout, lang);
            }
        }
        Err(e) => error!("Error removing deleted workouts from {serial}: {e}"),
    }

    let serial_q = serial.clone();
    let pending = match pool
        .run_in_connection(async move |conn| {
            let mut pending = Vec::new();
            for (id, workout) in
                WorkoutDevice::get_by_status(conn, &serial_q, DeviceStatus::PendingDelete).await?
            {
                // A workout renamed since sent is still under its old name on the device
                let previous = WorkoutDevice::get_previous_name(conn, id, &serial_q).await?;
                pending.push((id, workout, previous));
            }
            Ok(pending)
        })
        .await
    {
        Ok(pending) => pending,
        Err(e) => {
            error!("Error fetching pending workouts for deleting from {serial}: {e}");
            return;
        }
    };
    if pending.is_empty() {
        return;
    }

    // The previous name of each workout, if any, followed by the current one
    let names: Vec<&str> = pending
        .iter()
        .flat_map(|(_, workout, previous)| {
            previous.as_deref().into_iter().chain([workout.as_str()])
        })
        .collect();
    let mut outcomes = delete_workouts_from_device(mtp, &names, &serial)
        .await
        .into_iter();

    for (id, workout, previous) in &pending {
        let previous_outcome = previous
            .as_ref()
            .map(|_| outcomes.next().expect("one outcome per file"));
        let outcome = outcomes.next().expect("one outcome per file");

        if let Some(previous_outcome) = previous_outcome {
            let res = match previous_outcome {
                Ok(_) => forget_previous_name(pool, *id, &serial).await,
                Err(e) => Err(e),
            };
            if let Err(e) = res {
                error!("Error deleting previous file of workout '{workout}' from {serial}: {e}");
                continue;
            }
        }
        match outcome {
            Ok(deleted) => {
                clear_workout_pending(pool, workout, *id, &serial).await;
                if deleted {
                    info!("Workout '{workout}' deleted from device {serial}");
                    notify_workout_deleted(workout.clone(), lang);
                }
            }
            Err(e) => {
                error!("Error deleting workout '{workout}' from {serial}: {e}");
            }
        }
    }
}

/// Tells the user the workout was deleted from a device.
fn notify_workout_deleted(workout: String, lang: Languages) {
    show_notification(NotificationDefinition {
        title: workout,
        body: translate("ok_workout_delete", lang),
        kind: NotificationKind::Temporal,
    });
}

/// Downloads from `device` the step definitions of workouts that have activities recorded on it but no steps stored yet.
pub(super) async fn download_pending_workouts<R: Runtime>(
    pool: &DatabasePool,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    serial: &str,
) {
    let serial_q = serial.to_string();
    let pending_workouts = match pool
        .run_in_connection(async move |conn| Ok(Workout::get_without_steps(conn, &serial_q).await?))
        .await
    {
        Ok(pending) => pending,
        Err(e) => {
            error!("Error listing pending workouts for {}: {e}", serial);
            return;
        }
    };

    if pending_workouts.is_empty() {
        return;
    }

    // Locked only for the download, so a concurrent sync is not held back by DB work.
    let downloaded = mtp.lock().await.download_workouts(serial).await;

    match downloaded {
        Ok(files) => {
            store_pending_workouts(pool, app, &files, serial, &pending_workouts).await;
        }
        Err(e) => error!("Error downloading workouts from {}: {e}", serial),
    }
}

/// Stores the steps of the `pending_workouts` found among the `.fit` files fetched from the
/// device. Those that fail to parse or to be stored are kept as pending files.
async fn store_pending_workouts<R: Runtime>(
    pool: &DatabasePool,
    app: &AppHandle<R>,
    files: &[FitFile],
    serial: &str,
    pending_workouts: &[String],
) {
    // Every workout on the device gets downloaded; those not pending are just discarded
    let mut failed = Vec::new();
    let mut workouts_to_insert = Vec::new();
    // Parsing is CPU-bound and grows with the workouts on the device
    let to_parse = files.to_vec();
    let parsed = tokio::task::spawn_blocking(move || {
        to_parse
            .into_iter()
            .map(|file| Workout::try_from(FitParser::from_fit_file(file)))
            .collect::<Vec<_>>()
    })
    .await
    .expect("FIT parsing task panicked");
    for (file, parsed) in files.iter().zip(parsed) {
        match parsed {
            Ok(workout)
                if !workout.steps.is_empty() && pending_workouts.contains(&workout.name) =>
            {
                workouts_to_insert.push((workout, file))
            }
            Ok(_) => {}
            Err(e) => {
                error!("Error parsing workout file {}: {e}", file.name);
                failed.push(file);
            }
        }
    }

    let mut workout_ids: Vec<u16> = Vec::new();
    for (mut workout, file) in workouts_to_insert {
        let name = workout.name.clone();
        let res = pool
            .run_in_transaction(async move |tx| {
                Workout::store_steps(tx, &mut workout).await?;
                refresh_plate_notes(tx, Vec::new()).await?;
                Ok(workout.id)
            })
            .await;

        match res {
            Ok(id) => workout_ids.push(id),
            Err(e) => {
                error!("Error storing workout {} from {}: {}", name, serial, e);
                failed.push(file);
            }
        }
    }

    store_pending_files(
        &constants::PENDING_DOWNLOAD_WORKOUTS_FOLDER,
        serial,
        &failed,
    )
    .await;

    if !workout_ids.is_empty() {
        let _ = AddedWorkoutSteps(workout_ids).emit(app);
    }
}
