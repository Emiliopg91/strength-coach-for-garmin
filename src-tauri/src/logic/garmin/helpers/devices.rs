use rusqlite_orm::{database::DatabasePool, errors::DatabaseError};
use tauri::{AppHandle, Runtime};
use tauri_plugin_log::log::error;
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    ConnectHandle, dao::devices::Device, dto::devices::DeviceListItem,
    utils::events::DeviceDiscovered,
};

/// Serializes the registration of devices plugged by USB and listed by Connect, which read whether a
/// device is known before writing it: both can find a new one at the same time.
static ENROL_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Registers the `device` just plugged in by USB. Returns it as stored.
pub(super) async fn enrol_usb_device(
    pool: &DatabasePool,
    device: &Device,
) -> Result<Device, DatabaseError> {
    let mut enrolled = device.clone();
    let _guard = ENROL_LOCK.lock().await;
    pool.run_in_transaction(async move |tx| {
        Device::enrol_usb(tx, &mut enrolled).await?;
        Ok(enrolled)
    })
    .await
}

/// Mirrors the workout-capable devices of the Connect account into the database: enrolls new
/// ones, refreshes the Connect-owned fields of known ones and clears the `connect` flag of those
/// no longer listed. Emits `device_discovered` per added or changed device
/// Does nothing if the device list cannot be fetched.
pub(crate) async fn get_devices_from_connect<R: Runtime>(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    app: &AppHandle<R>,
) {
    if connect.logged_user().is_none() {
        return;
    }

    let devices = match connect.list_devices().await {
        Ok(devices) => devices,
        Err(e) => {
            error!("Error listing Connect devices: {e}");
            return;
        }
    };

    let listed: Vec<Device> = devices
        .iter()
        .filter(|d| d.workout_capable)
        .map(Device::from)
        .collect();

    let _guard = ENROL_LOCK.lock().await;
    let res = pool
        .run_in_transaction(async move |tx| {
            Ok(Device::sync_connect(tx, &listed)
                .await?
                .iter()
                .map(DeviceListItem::from)
                .collect::<Vec<_>>())
        })
        .await;

    match res {
        Ok(discovered) => {
            for device in discovered {
                let _ = DeviceDiscovered(device).emit(app);
            }
        }
        Err(e) => error!("Error syncing Connect devices: {e}"),
    }
}
