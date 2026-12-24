use std::{collections::HashMap, time::Duration};
use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;

use futures_util::StreamExt;
use mtp_rs::{MtpDevice, mtp::HotplugEvent};
use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info, warn};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::devices::Device,
    dto::{
        devices::DeviceListItem,
        notifications::{NotificationDefinition, NotificationKind},
    },
    garmin::mtp::errors::MtpError,
    logic::{
        garmin::{
            helpers::{
                devices::enrol_usb_device,
                mtp::{
                    activities::push_pending_activities,
                    schedule::send_schedule_to_device,
                    workouts::{
                        delete_pending_workouts, download_pending_workouts, push_pending_workouts,
                    },
                },
            },
            import_from_device,
        },
        settings_language,
    },
    utils::events::{
        ActivitiesAdded, DeviceConnected, DeviceDisconnected, FinishLoading, StartLoading,
    },
    utils::notifications::show_notification,
    utils::{
        constants,
        translations::{translate, translate_and_replace},
    },
};

/// Times a device just plugged in is tried to be opened, as it may be busy at first: the previous
/// instance of the app or the file manager can still be holding it.
/// Windows also has to set up the driver the first time it sees a device, which takes longer.
const OPEN_ATTEMPTS: u32 = if cfg!(windows) { 20 } else { 5 };
const OPEN_RETRY_DELAY: Duration = Duration::from_secs(1);

/// Opens the device just plugged in at `location_id` to learn which one it is. `None` if it isn't a
/// Garmin one or can't be opened, which is logged. It is identified by `serial`, the one it is listed
/// with over USB and looked up by later: on Windows the open device gives that of its driver.
async fn identify_device(location_id: u64, serial: &str) -> Option<Device> {
    for attempt in 1..=OPEN_ATTEMPTS {
        match MtpDevice::open_by_location(location_id).await {
            Ok(device) => {
                let parsed = Device::try_from(device.device_info());
                let _ = device.close().await;
                return parsed.ok().map(|device| Device {
                    serial: serial.to_string(),
                    ..device
                });
            }
            Err(e) if attempt < OPEN_ATTEMPTS => {
                warn!(
                    "Cannot open device {location_id}, retrying in {OPEN_RETRY_DELAY:?} \
                     ({attempt}/{OPEN_ATTEMPTS}): {e}"
                );
                tokio::time::sleep(OPEN_RETRY_DELAY).await;
            }
            Err(e) => error!("{}", MtpError::OpenDevice(location_id, e)),
        }
    }
    None
}

/// Spawns a background task that watches USB hotplug events and keeps the device list/DB/frontend in sync.
pub(crate) fn start_device_watcher<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
) {
    info!("Starting device monitor...");
    let (pool, settings, connect, mtp, app) = (
        pool.clone(),
        settings.clone(),
        connect.clone(),
        mtp.clone(),
        app.clone(),
    );
    tauri::async_runtime::spawn(async move {
        match mtp_rs::mtp::watch_devices() {
            Ok(mut watch) => {
                let mut devices: HashMap<String, Device> = HashMap::new();
                let mut locations: HashMap<u64, String> = HashMap::new();

                // On Linux, the watch only reads the udev netlink socket while polled, and a sync below can
                // take minutes: uevents of every subsystem pile up meanwhile until the kernel drops
                // them with ENOBUFS. A separate task keeps polling it and queues the events.
                let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                tauri::async_runtime::spawn(async move {
                    while let Some(event) = watch.next().await {
                        if tx.send(event).is_err() {
                            break;
                        }
                    }
                });

                while let Some(event) = rx.recv().await {
                    match event {
                        HotplugEvent::Arrived(info) => {
                            if info.vendor_id != constants::MTP_GARMIN_VENDOR_ID {
                                continue;
                            }
                            // A watch just plugged in shows up for a while in a mode that doesn't
                            // answer, without serial, before arriving again in MTP mode. Trying to
                            // open it would hold back that arrival
                            let Some(serial) = info.serial_number.as_deref() else {
                                info!("Waiting for a Garmin device to switch to MTP mode...");
                                continue;
                            };

                            if let Some(mut device) =
                                identify_device(info.location_id, serial).await
                            {
                                locations.insert(info.location_id, device.serial.clone());
                                on_device_connected(
                                    &pool,
                                    &settings,
                                    &connect,
                                    &mtp,
                                    &app,
                                    &mut device,
                                    &mut devices,
                                )
                                .await
                            }
                        }
                        HotplugEvent::Left(info) => {
                            if let Some(serial) = locations.remove(&info.location_id) {
                                on_device_disconnected(&settings, &app, &serial, &mut devices).await
                            }
                        }
                    }
                }
            }
            Err(e) => {
                error!("Could not initialize device monitor: {e}");
            }
        };
    });
}

async fn on_device_disconnected<R: Runtime>(
    settings: &SettingsLock,
    app: &AppHandle<R>,
    serial: &str,
    devices: &mut HashMap<String, Device>,
) {
    if let Some(device) = devices.remove(serial) {
        let _ = DeviceDisconnected(DeviceListItem::from(&device)).emit(app);

        let lang = settings_language(settings);

        info!("Disconnected Garmin {} ({})", device.model, device.serial);
        show_notification(NotificationDefinition {
            title: translate("device_disconnected", lang),
            body: device.name.clone(),
            kind: NotificationKind::Temporal,
        });
    }
}

async fn on_device_connected<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    device: &mut Device,
    devices: &mut HashMap<String, Device>,
) {
    // The initial scan and the hotplug watcher can both report the same device.
    if devices.contains_key(&device.serial) {
        return;
    }

    let lang = settings_language(settings);
    match enrol_usb_device(pool, device).await {
        Ok(enrolled) => *device = enrolled,
        Err(e) => {
            error!(
                "Error enrolling Garmin {} ({}): {}",
                device.model, device.serial, e
            );
            return;
        }
    }

    info!("Connected Garmin {} ({})", device.model, device.serial);
    devices.insert(device.serial.clone(), device.clone());

    show_notification(NotificationDefinition {
        title: translate("device_connected", lang),
        body: translate_and_replace("syncing_device", &[&device.name], lang),
        kind: NotificationKind::Temporal,
    });

    let _ = DeviceConnected(DeviceListItem::from(&*device)).emit(app);

    let serial = &device.serial;
    with_loading(app, async {
        // Every step uses the device: opened and its folders listed once for all of them
        mtp.lock().await.hold(serial).await;

        let imported = import_from_device(pool, settings, connect, mtp, app, serial)
            .await
            .unwrap_or(0);

        download_pending_workouts(pool, mtp, app, serial).await;
        delete_pending_workouts(pool, settings, mtp, serial).await;
        push_pending_workouts(pool, settings, mtp, serial).await;
        push_pending_activities(pool, settings, mtp, serial).await;
        // After the workouts, so the device already has the ones the schedule points to
        send_schedule_to_device(pool, settings, mtp, serial, false).await;

        mtp.lock().await.release().await;
        imported
    })
    .await;
}

/// Runs a sync between `StartLoading` and `FinishLoading`, then emits `ActivitiesAdded` if it
/// imported any activity.
async fn with_loading<R: Runtime>(app: &AppHandle<R>, sync: impl Future<Output = usize>) {
    let _ = StartLoading.emit(app);
    let imported = sync.await;
    let _ = FinishLoading.emit(app);
    if imported > 0 {
        let _ = ActivitiesAdded.emit(app);
    }
}
