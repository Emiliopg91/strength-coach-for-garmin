use chrono::{Local, NaiveDateTime, TimeZone};
use rusqlite_orm::{dao::Repository, database::DatabasePool};

use crate::{
    dao::{
        activity_device::ActivityDevice,
        device::{Device, DeviceRepository},
    },
    logic::{
        activities::helpers::edit::queue_activity_edit,
        devices::helpers::queue::device_activity_file_name,
    },
    tests::common,
    utils::constants,
};

const WATCH: &str = "watch";
const BIKE: &str = "bike";

/// Walking sport/sub-sport pair, present in the base schema seed data.
const WALKING: (u8, u8) = (11, 0);

/// Registers the USB watch, the Connect-only bike computer and the Connect pseudo-device, and a
/// strength activity at `date` recorded by `device` and linked to Connect with `on_connect`.
async fn setup(date: u32, device: Option<&'static str>, on_connect: bool) -> DatabasePool {
    setup_sport(date, device, on_connect, None).await
}

/// `setup` with the activity of `sport`, a sport/sub-sport pair, instead of a strength one.
async fn setup_sport(
    date: u32,
    device: Option<&'static str>,
    on_connect: bool,
    sport: Option<(u8, u8)>,
) -> DatabasePool {
    let db = common::test_db().await;
    db.run_in_transaction(async move |tx| {
        for (serial, usb) in [
            (WATCH, true),
            (BIKE, false),
            (constants::CONNECT_DEVICE_SERIAL, false),
        ] {
            DeviceRepository::insert()
                .or_ignore()
                .item(&mut Device {
                    serial: serial.to_string(),
                    model: serial.to_string(),
                    name: serial.to_string(),
                    last_activity_sync: None,
                    last_body_metric_sync: None,
                    usb,
                    connect: serial != constants::CONNECT_DEVICE_SERIAL,
                    strength_workout: true,
                })
                .execute_in(tx)
                .await?;
        }
        let mut activity = common::activity(date);
        activity.device = device.map(str::to_string);
        activity.connect_id = on_connect.then(|| "123".to_string());
        if let Some((sport, sub_sport)) = sport {
            activity.sport = sport;
            activity.sub_sport = sub_sport;
        }
        common::insert_activity(tx, activity).await;
        Ok(())
    })
    .await
    .unwrap();
    db
}

async fn queue_and_list(db: &DatabasePool, date: u32) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    db.run_in_transaction(async move |tx| {
        queue_activity_edit(tx, date).await?;
        Ok((
            ActivityDevice::get_pending(tx, constants::CONNECT_DEVICE_SERIAL).await?,
            ActivityDevice::get_pending(tx, WATCH).await?,
            ActivityDevice::get_pending(tx, BIKE).await?,
        ))
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn edits_are_queued_for_connect_and_the_device_that_recorded_them() {
    let db = setup(1_000, Some(WATCH), true).await;

    assert_eq!(
        queue_and_list(&db, 1_000).await,
        (vec![1_000], vec![1_000], vec![])
    );
}

#[tokio::test]
async fn edits_of_other_activities_than_strength_only_go_to_connect() {
    // Only strength activities are written as FIT files for the device
    let db = setup_sport(1_000, Some(WATCH), true, Some(WALKING)).await;

    assert_eq!(
        queue_and_list(&db, 1_000).await,
        (vec![1_000], vec![], vec![])
    );
}

#[tokio::test]
async fn edits_skip_connect_when_unlinked_and_wait_for_devices_not_used_over_usb_yet() {
    let db = setup(1_000, Some(BIKE), true).await;
    assert_eq!(
        queue_and_list(&db, 1_000).await,
        (vec![1_000], vec![], vec![1_000])
    );

    let db = setup(2_000, Some(WATCH), false).await;
    assert_eq!(
        queue_and_list(&db, 2_000).await,
        (vec![], vec![2_000], vec![])
    );

    let db = setup(3_000, None, false).await;
    assert_eq!(queue_and_list(&db, 3_000).await, (vec![], vec![], vec![]));

    let db = setup(4_000, Some("unregistered"), false).await;
    assert_eq!(queue_and_list(&db, 4_000).await, (vec![], vec![], vec![]));
}

#[tokio::test]
async fn sent_edits_leave_the_queue_until_edited_again() {
    let db = setup(1_000, Some(WATCH), true).await;
    queue_and_list(&db, 1_000).await;

    let pending = db
        .run_in_connection(async move |conn| {
            ActivityDevice::clear_pending(conn, 1_000, WATCH).await?;
            Ok(ActivityDevice::get_pending(conn, WATCH).await?)
        })
        .await
        .unwrap();
    assert!(pending.is_empty());

    assert_eq!(queue_and_list(&db, 1_000).await.1, vec![1_000]);
}

#[test]
fn device_files_are_named_after_the_local_start_time() {
    let timestamp = 1_794_938_867;
    let name = device_activity_file_name(timestamp);

    let stem = name.strip_suffix(".fit").unwrap();
    let parsed = NaiveDateTime::parse_from_str(stem, "%Y-%m-%d-%H-%M-%S").unwrap();
    assert_eq!(
        Local.from_local_datetime(&parsed).unwrap().timestamp(),
        timestamp as i64
    );
}
