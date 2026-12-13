use chrono::{Local, TimeZone};
use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info};

use crate::{
    MtpLock, SettingsLock,
    dao::{activity::Activity, activity_device::ActivityDevice},
    fit::writer::FitWriter,
    logic::{fit_settings, garmin::helpers::deliveries::PUSH_LOCK},
    utils::constants,
};

/// Name the device gives the file of the activity started at `timestamp`: its local start time.
pub(crate) fn device_activity_file_name(timestamp: u32) -> String {
    Local
        .timestamp_opt(timestamp as i64, 0)
        .unwrap()
        .format("%Y-%m-%d-%H-%M-%S.fit")
        .to_string()
}

/// Replaces on the device `serial` the files of the activities it recorded that were edited since,
/// with files regenerated from the database under the name of the original, removing each queue
/// entry once uploaded.
pub(super) async fn push_pending_activities(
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
            let mut activities = Vec::new();
            for timestamp in ActivityDevice::get_pending(conn, &serial_q).await? {
                // A deleted activity takes its queue entries with it
                if let Some(activity) = Activity::get_full(conn, timestamp).await? {
                    activities.push(activity);
                }
            }
            Ok(activities)
        })
        .await
    {
        Ok(pending) => pending,
        Err(e) => {
            error!("Error fetching pending activities for pushing to {serial}: {e}");
            return;
        }
    };
    if pending.is_empty() {
        return;
    }

    let (lang, weight_unit) = fit_settings(settings);
    // Encoding is blocking work
    let encoded = tokio::task::spawn_blocking(move || {
        pending
            .iter()
            .map(|a| (a.date, FitWriter::from(a).into_bytes(lang, weight_unit)))
            .collect::<Vec<_>>()
    })
    .await
    .expect("FIT writing task panicked");

    let mut dates = Vec::with_capacity(encoded.len());
    let mut files = Vec::with_capacity(encoded.len());
    for (date, bytes) in encoded {
        match bytes {
            Ok(bytes) => {
                dates.push(date);
                files.push((device_activity_file_name(date), bytes));
            }
            Err(e) => error!("Error encoding activity {date} for {serial}: {e}"),
        }
    }
    if files.is_empty() {
        return;
    }

    let uploaded = mtp
        .lock()
        .await
        .upload_files(&serial, constants::MTP_GARMIN_ACTIVITY_FOLDER, files)
        .await;
    let outcomes = match uploaded {
        Ok(outcomes) => outcomes,
        Err(e) => {
            error!("Error pushing pending activities to {serial}: {e}");
            return;
        }
    };
    for (date, outcome) in dates.into_iter().zip(outcomes) {
        if let Err(e) = outcome {
            error!("Error pushing activity {date} to {serial}: {e}");
            continue;
        }
        info!("Activity {date} replaced on device {serial}");
        let device = serial.clone();
        if let Err(e) = pool
            .run_in_connection(async move |conn| {
                Ok(ActivityDevice::clear_pending(conn, date, &device).await?)
            })
            .await
        {
            error!("Error clearing the queue entry of activity {date} for {serial}: {e}");
        }
    }
}
