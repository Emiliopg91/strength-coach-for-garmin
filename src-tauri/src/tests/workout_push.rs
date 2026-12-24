use rusqlite_orm::{dao::Repository, database::DatabasePool};

use crate::{
    dao::{
        devices::{Device, DeviceRepository},
        workouts::{
            Workout, WorkoutRepository,
            device::{DeviceStatus, WorkoutDevice, WorkoutDeviceRepository},
        },
    },
    tests::common,
    utils::constants,
};

const LINKED: &str = "linked";
const LINKED_SENT: &str = "linked_sent";
const USB_ONLY: &str = "usb_only";

/// Ids of the workouts "a" and "b", inserted in that order on an empty database
const A: u16 = 1;
const B: u16 = 2;

async fn setup() -> DatabasePool {
    let db = common::test_db().await;
    db.run_in_transaction(async move |tx| {
        for name in ["a", "b"] {
            WorkoutRepository::insert()
                .item(&mut Workout {
                    id: 0,
                    name: name.to_string(),
                    enabled: true,
                    notes: None,
                    steps: Vec::new(),
                    connect_id: None,
                    connect_created_time: None,
                    progression: true,
                    auto_notes: true,
                    deleted: false,
                })
                .execute_in(tx)
                .await?;
        }

        for (serial, connect) in [(LINKED, true), (LINKED_SENT, true), (USB_ONLY, false)] {
            DeviceRepository::insert()
                .item(&mut Device {
                    serial: serial.to_string(),
                    model: "model".to_string(),
                    name: "model".to_string(),
                    last_activity_sync: None,
                    last_body_composition_sync: None,
                    usb: !connect,
                    connect,
                    strength_workout: true,
                })
                .execute_in(tx)
                .await?;
        }

        for (workout, device, pending) in [
            (A, LINKED, true),
            (A, LINKED_SENT, false),
            (A, USB_ONLY, true),
            (B, LINKED, true),
        ] {
            WorkoutDeviceRepository::insert()
                .item(&mut WorkoutDevice {
                    workout,
                    device: device.to_string(),
                    status: if pending {
                        DeviceStatus::PendingUpload
                    } else {
                        DeviceStatus::Ok
                    },
                    previous_name: None,
                })
                .execute_in(tx)
                .await?;
        }
        Ok(())
    })
    .await
    .unwrap();
    db
}

#[tokio::test]
async fn only_linked_devices_still_waiting_for_the_workout_are_returned() {
    let db = setup().await;

    let serials = db
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::get_pending_connect_devices(conn, A).await?)
        })
        .await
        .unwrap();

    assert_eq!(serials, [LINKED]);
}

#[tokio::test]
async fn workout_without_entries_has_no_devices() {
    let db = setup().await;

    let serials = db
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::get_pending_connect_devices(conn, 3).await?)
        })
        .await
        .unwrap();

    assert_eq!(serials, Vec::<String>::new());
}

async fn connect_entry(db: &DatabasePool, workout: u16) -> Option<DeviceStatus> {
    WorkoutDeviceRepository::select_by_id(db, workout, constants::CONNECT_DEVICE_SERIAL)
        .await
        .unwrap()
        .map(|e| e.status)
}

#[tokio::test]
async fn connect_pending_is_created_and_cleared() {
    let db = setup().await;
    let workouts = [A, B];

    let all = workouts;
    db.run_in_transaction(async move |tx| {
        Ok(WorkoutDevice::set_connect_status(tx, &all, DeviceStatus::PendingUpload).await?)
    })
    .await
    .unwrap();
    assert_eq!(
        connect_entry(&db, A).await,
        Some(DeviceStatus::PendingUpload)
    );
    assert_eq!(
        connect_entry(&db, B).await,
        Some(DeviceStatus::PendingUpload)
    );

    db.run_in_transaction(async move |tx| {
        Ok(WorkoutDevice::set_connect_status(tx, &workouts[..1], DeviceStatus::Ok).await?)
    })
    .await
    .unwrap();
    assert_eq!(connect_entry(&db, A).await, Some(DeviceStatus::Ok));
    assert_eq!(
        connect_entry(&db, B).await,
        Some(DeviceStatus::PendingUpload)
    );
}

#[tokio::test]
async fn connect_pending_is_not_a_linked_device() {
    let db = setup().await;

    db.run_in_transaction(async move |tx| {
        Ok(WorkoutDevice::set_connect_status(tx, &[B], DeviceStatus::PendingUpload).await?)
    })
    .await
    .unwrap();
    let serials = db
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::get_pending_connect_devices(conn, B).await?)
        })
        .await
        .unwrap();

    assert_eq!(serials, [LINKED]);
}

#[tokio::test]
async fn only_workouts_pending_for_connect_are_listed() {
    let db = setup().await;

    db.run_in_transaction(async move |tx| {
        WorkoutDevice::set_connect_status(tx, &[A], DeviceStatus::Ok).await?;
        WorkoutDevice::set_connect_status(tx, &[B], DeviceStatus::PendingUpload).await?;
        Ok(())
    })
    .await
    .unwrap();
    let pending = db
        .run_in_connection(async move |conn| {
            Ok(WorkoutDevice::get_by_status(
                conn,
                constants::CONNECT_DEVICE_SERIAL,
                DeviceStatus::PendingUpload,
            )
            .await?)
        })
        .await
        .unwrap();

    // Workouts pending only for real devices are not listed
    assert_eq!(pending, [(B, "b".to_string())]);
}

#[tokio::test]
async fn devices_get_enabled_workouts_and_lose_the_disabled_ones() {
    let db = setup().await;

    let status = async |workout| {
        db.run_in_connection(async move |conn| {
            let mut statuses = Vec::new();
            for status in [
                DeviceStatus::Ok,
                DeviceStatus::PendingUpload,
                DeviceStatus::PendingDelete,
            ] {
                let on_device = WorkoutDevice::get_by_status(conn, LINKED_SENT, status).await?;
                if on_device.iter().any(|(id, _)| *id == workout) {
                    statuses.push(status);
                }
            }
            Ok(statuses)
        })
        .await
        .unwrap()
    };
    let set_enabled = async |enabled| {
        db.run_in_transaction(async move |tx| Ok(Workout::set_enabled(tx, A, enabled).await?))
            .await
            .unwrap();
    };
    let edit = async || {
        db.run_in_transaction(async move |tx| {
            Ok(WorkoutDevice::requeue_on_devices(tx, &[A]).await?)
        })
        .await
        .unwrap();
    };

    assert_eq!(status(A).await, [DeviceStatus::Ok]);
    set_enabled(false).await;
    assert_eq!(status(A).await, [DeviceStatus::PendingDelete]);
    edit().await;
    assert_eq!(status(A).await, [DeviceStatus::PendingDelete]);

    // Once deleted from the device, a change doesn't queue it either
    db.run_in_connection(
        async |conn| Ok(WorkoutDevice::clear_pending(conn, A, LINKED_SENT).await?),
    )
    .await
    .unwrap();
    edit().await;
    assert_eq!(status(A).await, [DeviceStatus::Ok]);

    set_enabled(true).await;
    assert_eq!(status(A).await, [DeviceStatus::PendingUpload]);
}
