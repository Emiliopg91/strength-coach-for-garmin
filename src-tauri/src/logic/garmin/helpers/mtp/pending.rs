use rusqlite_orm::database::DatabasePool;

use crate::{
    MtpLock, SettingsLock,
    logic::garmin::helpers::mtp::{
        activities::push_pending_activities,
        transfer::connected_serials,
        workouts::{delete_pending_workouts, push_pending_workouts},
    },
};

/// Uploads the pending workouts of every device plugged in by USB. The rest keep them pending for
/// the next plug: Connect only gets the workout itself, never a delivery to a device.
pub(crate) async fn push_pending_to_usb(
    pool: &DatabasePool,
    settings: &SettingsLock,
    mtp: &MtpLock,
) {
    for serial in connected_serials(mtp).await {
        push_pending_workouts(pool, settings, mtp, &serial).await;
        push_pending_activities(pool, settings, mtp, &serial).await;
    }
}

/// Delete the pending workouts of every currently connected device.
pub(crate) async fn delete_pending_from_connected(
    pool: &DatabasePool,
    settings: &SettingsLock,
    mtp: &MtpLock,
) {
    for serial in connected_serials(mtp).await {
        delete_pending_workouts(pool, settings, mtp, &serial).await;
    }
}
