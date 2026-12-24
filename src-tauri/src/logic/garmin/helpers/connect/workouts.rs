use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info};

use crate::{
    ConnectHandle, SettingsLock,
    dao::{
        devices::Device,
        user::WeightUnit,
        workouts::{
            Workout,
            device::{DeviceStatus, WorkoutDevice},
        },
    },
    dto::connect::ConnectWorkout,
    logic::{
        garmin::helpers::deliveries::{PUSH_LOCK, finish_push, workout_name},
        report_error, settings_language,
    },
};

/// Serializes the workout uploads and removals: two uploads at once of a workout Connect lacks would
/// create it twice, an older version could land after a newer one, and a workout deleted while being
/// uploaded would stay in Connect.
static UPLOAD_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Uploads the workout `id` to Connect, notifying the user if it fails.
/// The workout is left pending of upload on failure and cleared on success.
pub(super) async fn send_workout_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u16,
) -> Result<String, String> {
    let res = upload_workout_connect(pool, settings, connect, id).await;
    mark_connect_status(pool, &[id], upload_status(&res)).await;
    res.map_err(|e| {
        report_error(
            e,
            settings,
            "error_workout_send_connect",
            "Error sending workout to Garmin Connect",
        )
    })
}

/// Uploads the just modified `workouts` to Connect, or leaves them pending of upload when no
/// user is logged in.
pub(crate) async fn sync_workouts_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    workouts: &[u16],
) {
    if workouts.is_empty() {
        return;
    }

    if connect.logged_user().is_some() {
        for workout in workouts {
            let _ = send_workout_connect(pool, settings, connect, *workout).await;
        }
    } else {
        mark_connect_status(pool, workouts, DeviceStatus::PendingUpload).await;
    }
}

/// Copies into the database the Connect creation time of the workouts already uploaded.
/// Failures are only logged, as the next alignment or upload retries them.
pub(super) async fn align_workouts_connect(pool: &DatabasePool, connect: &ConnectHandle) {
    let listed = connect.list_workouts().await;
    let listed = match listed {
        Ok(listed) => listed,
        Err(e) => {
            error!("Error listing Connect workouts to align them: {e}");
            return;
        }
    };

    let created_times: Vec<(String, u32)> = listed
        .into_iter()
        .filter_map(|w| w.created_date.map(|c| (w.workout_id.to_string(), c)))
        .collect();
    let res = pool
        .run_in_transaction(async move |tx| {
            Ok(Workout::set_connect_created_times(tx, &created_times).await?)
        })
        .await;

    match res {
        Ok(0) => {}
        Ok(changed) => info!("Aligned the Connect creation time of {changed} workouts"),
        Err(e) => error!("Error storing the Connect creation time of workouts: {e}"),
    }
}

/// Status in Connect of a workout after uploading it with the outcome `res`.
pub(super) fn upload_status(res: &Result<String, String>) -> DeviceStatus {
    match res {
        Ok(_) => DeviceStatus::Ok,
        Err(_) => DeviceStatus::PendingUpload,
    }
}

pub(super) async fn mark_connect_status(
    pool: &DatabasePool,
    workouts: &[u16],
    status: DeviceStatus,
) {
    let workouts = workouts.to_vec();
    let res = pool
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::set_connect_status(conn, &workouts, status).await?)
        })
        .await;

    if let Err(e) = res {
        error!("Error updating Connect upload status: {e}");
    }
}

/// Uploads the workout `id` to Connect and stores the keys Connect gives it. Errors start with the
/// name of the workout once loaded.
pub(super) async fn upload_workout_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u16,
) -> Result<String, String> {
    // Held from reading the workout to storing its keys
    let _guard = UPLOAD_LOCK.lock().await;
    let weight_unit = settings.read().unwrap().weight_unit;

    let workout = pool
        .run_in_connection(async move |conn| Ok(Workout::get_with_exercises(conn, id).await?))
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Workout {id} not found"))?;

    let name = workout.name.clone();
    upload_loaded_workout_connect(pool, connect, workout, weight_unit)
        .await
        .map_err(|e| format!("{name}: {e}"))
}

async fn upload_loaded_workout_connect(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    mut workout: Workout,
    weight_unit: WeightUnit,
) -> Result<String, String> {
    let original_id = workout.connect_id.clone();
    let original_created = workout.connect_created_time;

    // The listing gives the id of a workout already in Connect under this name, and the creation
    // time of one already uploaded
    if workout.connect_id.is_none() || workout.connect_created_time.is_none() {
        let listed = connect.list_workouts().await.map_err(|e| e.to_string())?;
        let found = match workout.connect_id.as_deref() {
            Some(id) => listed.into_iter().find(|w| w.workout_id.to_string() == id),
            None => {
                // One pending of removal belongs to a deleted workout that had the same name
                let deleted = pool
                    .run_in_connection(async |conn| {
                        Ok(Workout::get_deleted_connect_ids(conn).await?)
                    })
                    .await
                    .map_err(|e| e.to_string())?;
                listed.into_iter().find(|w| {
                    w.workout_name == workout.name && !deleted.contains(&w.workout_id.to_string())
                })
            }
        };
        if let Some(found) = found {
            workout.connect_id = Some(found.workout_id.to_string());
            workout.connect_created_time = found.created_date;
        }
    }

    let payload = ConnectWorkout::from(&workout, weight_unit);
    match workout.connect_id.as_deref() {
        Some(id) => {
            let id = id
                .parse::<u64>()
                .map_err(|e| format!("Invalid Connect workout id '{id}': {e}"))?;
            connect
                .update_workout(id, &payload)
                .await
                .map_err(|e| e.to_string())?;
        }
        None => {
            let created = connect
                .create_workout(&payload)
                .await
                .map_err(|e| e.to_string())?;
            workout.connect_id = Some(created.workout_id.to_string());
            workout.connect_created_time = created.created_date;
        }
    }

    let connect_id = workout.connect_id.clone().unwrap();
    if workout.connect_id != original_id || workout.connect_created_time != original_created {
        let uploaded_id = connect_id.clone();
        pool.run_in_transaction(async move |tx| {
            if Workout::get(tx, workout.id).await?.is_none() {
                // Deleted during the upload, when its Connect id wasn't known yet
                return Ok(Workout::set_deleted_connect_id(tx, workout.id, &uploaded_id).await?);
            }
            Ok(workout.set_connect_keys(tx).await?)
        })
        .await
        .map_err(|e| e.to_string())?;
    }

    Ok(connect_id)
}

/// Removes the deleted workouts from Connect. Those that fail are left for the next attempt, and the
/// last error is returned.
pub(crate) async fn delete_pending_workouts_from_connect(
    pool: &DatabasePool,
    connect: &ConnectHandle,
) -> Result<(), String> {
    // Waits for an upload under way, which stores its Connect id if it was deleted meanwhile
    let _guard = UPLOAD_LOCK.lock().await;
    let pending = pool
        .run_in_connection(async |conn| Ok(Workout::get_deleted_connect_ids(conn).await?))
        .await
        .map_err(|e| e.to_string())?;

    let mut res = Ok(());
    for id in pending {
        if let Err(e) = delete_workout_connect(pool, connect, id).await {
            res = Err(e);
        }
    }
    purge(pool).await;
    res
}

/// Deletes for good the deleted workouts without copies left.
pub(crate) async fn purge_deleted_workouts(pool: &DatabasePool) {
    // One being uploaded for the first time still looks as not being in Connect
    let _guard = UPLOAD_LOCK.lock().await;
    purge(pool).await;
}

/// [`purge_deleted_workouts`] with the upload lock already held.
async fn purge(pool: &DatabasePool) {
    if let Err(e) = pool
        .run_in_connection(async |conn| Ok(Workout::purge_deleted(conn).await?))
        .await
    {
        error!("Error purging the deleted workouts: {e}");
    }
}

/// Removes the deleted workout `connect_id` from Connect and then forgets that id.
async fn delete_workout_connect(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    connect_id: String,
) -> Result<(), String> {
    let id = connect_id
        .parse::<u64>()
        .map_err(|e| format!("Invalid Connect workout id '{connect_id}': {e}"))?;
    connect
        .delete_workout(id)
        .await
        .map_err(|e| e.to_string())?;

    pool.run_in_connection(async move |conn| {
        Ok(Workout::clear_deleted_connect_id(conn, &connect_id).await?)
    })
    .await
    .map_err(|e| e.to_string())
}

/// Queues the workout `id` in Connect for delivery to the device `serial`, first uploading the
/// workout to Connect if it has no Connect id yet.
pub(in crate::logic::garmin) async fn queue_workout_on_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u16,
    serial: &str,
) -> Result<(), String> {
    let fetch_workout = async || {
        pool.run_in_connection(async move |conn| Ok(Workout::get(conn, id).await?))
            .await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Workout {id} not found"))
    };

    let mut workout = fetch_workout().await?;
    if workout.connect_id.is_none() {
        send_workout_connect(pool, settings, connect, id).await?;
        workout = fetch_workout().await?;
    }
    let connect_id = workout
        .connect_id
        .ok_or_else(|| format!("Workout {} has no Connect id", workout.name))?;
    let workout_id = connect_id
        .parse::<u64>()
        .map_err(|e| format!("Invalid Connect workout id '{connect_id}': {e}"))?;
    let unit_id = Device::unit_id_from_serial(serial).map_err(|e| e.to_string())?;

    connect
        .send_workout_to_device(workout_id, &workout.name, unit_id)
        .await
        .map_err(|e| e.to_string())
}

/// Delivers a just enabled `workout` through Connect to the linked devices still waiting for it,
/// so call it after `push_pending_to_usb` for USB to take precedence.
pub(crate) async fn send_enabled_workout_to_connect_devices(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u16,
) {
    if connect.logged_user().is_none() {
        return;
    }

    // Held for the whole run: a waiting caller re-reads the queue after this one has cleared it
    let _guard = PUSH_LOCK.lock().await;
    let serials = match pool
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::get_pending_connect_devices(conn, id).await?)
        })
        .await
    {
        Ok(serials) => serials,
        Err(e) => {
            error!("Error fetching Connect devices waiting for workout {id}: {e}");
            return;
        }
    };
    if serials.is_empty() {
        return;
    }

    let workout = workout_name(pool, id).await;
    let lang = settings_language(settings);
    for serial in serials {
        if let Err(e) = queue_workout_on_connect(pool, settings, connect, id, &serial).await {
            error!("Error pushing pending workout '{workout}' to {serial}: {e}");
            continue;
        }
        finish_push(pool, &workout, id, &serial, lang).await;
    }
}
