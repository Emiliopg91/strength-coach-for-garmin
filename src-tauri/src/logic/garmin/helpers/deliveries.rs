use rusqlite_orm::{database::DatabasePool, errors::DatabaseError};
use tauri_plugin_log::log::{error, info};

use crate::{
    dao::{
        workout::Workout,
        workout_device::{DeviceStatus, WorkoutDevice},
    },
    dto::notifications::{NotificationDefinition, NotificationKind},
    utils::notifications::show_notification,
    utils::translations::{Languages, translate},
};

/// Serializes pending pushes so concurrent triggers don't upload the same queue twice.
pub(super) static PUSH_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Records that the device `serial` has the workout, so later changes (e.g. progressions) get
/// re-sent to it. An existing entry is kept as it is.
pub(in crate::logic::garmin) async fn register_workout_on_device(
    pool: &DatabasePool,
    workout: u16,
    serial: &str,
) -> Result<usize, DatabaseError> {
    let serial = serial.to_string();
    pool.run_in_connection(async move |conn| {
        Ok(WorkoutDevice::insert_or_ignore(conn, workout, &serial).await?)
    })
    .await
}

/// Records the workout for the device `serial` with `status`, replacing any existing entry.
pub(in crate::logic::garmin) async fn set_workout_on_device(
    pool: &DatabasePool,
    workout: u16,
    serial: &str,
    status: DeviceStatus,
) -> Result<usize, DatabaseError> {
    let serial = serial.to_string();
    pool.run_in_connection(async move |conn| {
        Ok(WorkoutDevice::insert_or_replace(conn, workout, &serial, status).await?)
    })
    .await
}

/// Name of the workout `id`, for logs and notifications; its id if it can't be read.
pub(in crate::logic::garmin) async fn workout_name(pool: &DatabasePool, id: u16) -> String {
    pool.run_in_connection(async move |conn| Ok(Workout::get(conn, id).await?))
        .await
        .ok()
        .flatten()
        .map_or_else(|| id.to_string(), |workout| workout.name)
}

/// Takes the workout off the queue of the device `serial`, logging a failure.
pub(super) async fn clear_workout_pending(
    pool: &DatabasePool,
    workout: &str,
    id: u16,
    serial: &str,
) {
    let device = serial.to_string();
    if let Err(e) = pool
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::clear_pending(conn, id, &device).await?)
        })
        .await
    {
        error!("Error clearing the queue entry of workout '{workout}' for {serial}: {e}");
    }
}

/// Removes the queue entry of a workout just sent to the device `serial` and notifies it.
pub(super) async fn finish_push(
    pool: &DatabasePool,
    workout: &str,
    id: u16,
    serial: &str,
    lang: Languages,
) {
    clear_workout_pending(pool, workout, id, serial).await;
    notify_workout_sent(workout, serial, lang);
}

/// Tells the user the workout was sent to a device.
pub(in crate::logic::garmin) fn notify_workout_sent(workout: &str, serial: &str, lang: Languages) {
    info!("Workout '{workout}' sent to device {serial}");
    show_notification(NotificationDefinition {
        title: workout.to_string(),
        body: translate("ok_workout_send", lang),
        kind: NotificationKind::Temporal,
    });
}

/// Tells the user the workout will be sent to a device the next time it is plugged in.
pub(in crate::logic::garmin) fn notify_workout_pending(
    workout: &str,
    serial: &str,
    lang: Languages,
) {
    info!("Workout '{workout}' pending to be sent to device {serial}");
    show_notification(NotificationDefinition {
        title: workout.to_string(),
        body: translate("pending_workout_send", lang),
        kind: NotificationKind::Temporal,
    });
}
