use chrono::{Local, NaiveDateTime, TimeZone};
use rusqlite_orm::{dao::Repository, database::DatabasePool};

use crate::{
    ConnectHandle,
    dao::{
        activity::Activity,
        activity_device::ActivityDevice,
        device::{Device, DeviceRepository},
    },
    garmin::connect::{ActivityEffort, ConnectClient},
    logic::{
        activities::helpers::edit::{apply_activity_effort, queue_activity_edit},
        garmin::helpers::{
            connect::activities::sync_activity_effort, mtp::activities::device_activity_file_name,
        },
        prompts::helpers::requests::{AppPrompter, Prompts},
    },
    tests::common,
    utils::constants,
    utils::events::EventSink,
};

const WATCH: &str = "watch";
const BIKE: &str = "bike";

/// Registers the USB watch, the Connect-only bike computer and the Connect pseudo-device, and an
/// activity at `date` recorded by `device` and linked to Connect with `on_connect`.
async fn setup(date: u32, device: Option<&'static str>, on_connect: bool) -> DatabasePool {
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

#[tokio::test]
async fn an_effort_that_cannot_be_sent_queues_the_activity_just_for_connect() {
    let prompter = AppPrompter::new(Prompts::default(), EventSink::new(|_| Ok(())));
    let connect = ConnectHandle::new(ConnectClient::new(|_| {}, prompter));

    // Nobody is logged in, whether the activity is linked to Connect or not yet
    for on_connect in [true, false] {
        let db = setup(1_000, Some(WATCH), on_connect).await;

        sync_activity_effort(&db, &connect, 1_000, ActivityEffort::Rpe(Some(7))).await;

        let pending = db
            .run_in_connection(async |conn| {
                Ok((
                    ActivityDevice::get_pending(conn, constants::CONNECT_DEVICE_SERIAL).await?,
                    ActivityDevice::get_pending(conn, WATCH).await?,
                ))
            })
            .await
            .unwrap();
        assert_eq!(pending, (vec![1_000], vec![]));
    }
}

#[tokio::test]
async fn an_effort_is_queued_as_it_is_stored_unless_it_can_be_sent_now() {
    // Linked to Connect, Connect available -> sent now, queued
    for (on_connect, available, sent, queued) in [
        (true, true, true, vec![]),
        (true, false, false, vec![1_000]),
        (false, true, false, vec![1_000]),
    ] {
        let db = setup(1_000, Some(WATCH), on_connect).await;
        let effort = ActivityEffort::Feeling(Some(3));

        let outcome = db
            .run_in_connection(async move |conn| {
                let send = apply_activity_effort(conn, 1_000, effort, available).await?;
                let pending =
                    ActivityDevice::get_pending(conn, constants::CONNECT_DEVICE_SERIAL).await?;
                let feeling = Activity::get_feeling(conn, 1_000).await?;
                // Unchanged, or of an activity that isn't stored: nothing to send
                let again = apply_activity_effort(conn, 1_000, effort, true).await?;
                let unknown = apply_activity_effort(conn, 9_000, effort, false).await?;
                Ok((send, pending, feeling, again, unknown))
            })
            .await
            .unwrap();
        assert_eq!(outcome, (sent, queued, Some(3), false, false));
    }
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
