pub mod commands;
pub mod helpers;

use std::collections::BTreeSet;

use rusqlite_orm::{database::DatabasePool, errors::DatabaseError};
use tauri_plugin_log::log::{error, info};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{activity_pending::ActivityPending, body_metric::BodyMetric, device::Device},
    dto::notifications::{NotificationDefinition, NotificationKind},
    garmin::connect::client::CalendarItemType,
    logic::{
        activities::helpers::import::{finish_activity_import, import_pending_activities},
        connect::helpers::{
            device_sync::get_devices_from_connect,
            workout_sync::{queue_workout_on_connect, up_to_date_connect},
        },
        devices::helpers::{
            queue::{set_workout_on_device, workout_name},
            transfer::notify_workout_sent,
        },
        events::{BackendEvent, EventSink},
        notifications::show_notification,
        report_error, settings_language,
    },
    utils::{
        constants,
        translations::{translate, translate_and_replace},
    },
};

pub async fn import_from_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    events: &EventSink,
) -> Result<usize, String> {
    let res: Result<_, String> = async {
        let ((mut device, existing), not_downloaded) = pool
            .run_in_connection(async |conn| {
                Ok((
                    Device::get_connect_import_state(conn).await?,
                    ActivityPending::get(conn, constants::CONNECT_DEVICE_SERIAL).await?,
                ))
            })
            .await
            .map_err(|e| e.to_string())?;

        let calendar_items = connect
            .list_recent_calendar_items()
            .await
            .map_err(|e| e.to_string())?;

        // The calendar only covers the last days: those that failed before may no longer be there
        let pending: BTreeSet<u64> = calendar_items
            .iter()
            .filter(|e| {
                e.item_type == CalendarItemType::Activity
                    && e.start_timestamp_local
                        .is_some_and(|d| !existing.contains(&d))
            })
            .filter_map(|e| e.id)
            .chain(not_downloaded.iter().filter_map(|id| id.parse().ok()))
            .collect();

        let downloaded = connect
            .download_activities(&Vec::from_iter(pending))
            .await
            .map_err(|e| e.to_string())?;

        // The mark only follows what Connect has listed, so activities uploaded late are not
        // missed. Their places are looked up once finished, with the rest of activities pending it.
        import_pending_activities(pool, connect, downloaded, &mut device, None)
            .await
            .map_err(|e: DatabaseError| e.to_string())
    }
    .await;

    finish_activity_import(pool, settings, connect, mtp, events, res)
}

pub async fn import_weight_from_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<usize, String> {
    let fetched = fetch_weight(pool, connect).await;
    store_weight(pool, settings, fetched).await
}

/// Weight entries fetched from Connect, with the dates of the measurements already stored.
type FetchedWeight = (Vec<BodyMetric>, BTreeSet<u32>);

/// Downloads the Connect weight entries logged since the newest stored measurement.
async fn fetch_weight(
    pool: &DatabasePool,
    connect: &ConnectHandle,
) -> Result<FetchedWeight, String> {
    let existing = pool
        .run_in_connection(async |conn| Ok(BodyMetric::get_dates(conn).await?))
        .await
        .map_err(|e| e.to_string())?;

    let entries = connect
        .list_weight(existing.last().copied())
        .await
        .map_err(|e| e.to_string())?;

    Ok((entries, existing))
}

/// Stores the new entries of `fetched` and notifies how it went. Returns how many were added.
async fn store_weight(
    pool: &DatabasePool,
    settings: &SettingsLock,
    fetched: Result<FetchedWeight, String>,
) -> Result<usize, String> {
    let res: Result<usize, String> = async {
        let (mut entries, existing) = fetched?;
        if entries.is_empty() {
            return Ok(0);
        }
        pool.run_in_transaction(async move |tx| {
            Ok(BodyMetric::insert_new(tx, &mut entries, &existing).await?)
        })
        .await
        .map_err(|e| e.to_string())
    }
    .await;

    match res {
        Ok(0) => {
            info!("No measures added");
            Ok(0)
        }
        Ok(added) => {
            info!("Measures {} added succesfully", added);
            let lang = settings_language(settings);
            show_notification(NotificationDefinition {
                title: translate("ok_import_body_measures", lang),
                body: translate_and_replace(
                    "imported_n_body_measures",
                    &[&added.to_string()],
                    lang,
                ),
                kind: NotificationKind::Temporal,
            });
            Ok(added)
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_adding_body_measures",
            "Error adding measures",
        )),
    }
}

/// Whether Connect has to be imported when the app starts: the user enabled it and is logged in.
pub fn imports_on_start(settings: &SettingsLock, connect: &ConnectHandle) -> bool {
    settings.read().unwrap().sync_on_start && connect.logged_user().is_some()
}

/// Imports the activities and body metrics of Connect, letting the frontend know what was added.
/// Both are downloaded at once, but the body metrics are stored after the activities: SQLite fails
/// a transaction that writes after reading if another one committed in between. Each import notifies
/// its own errors, except when both fail, like being offline, which is only reported once.
pub async fn import_on_start(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    events: &EventSink,
) {
    info!("Importing from Connect on start...");
    let (activities, weight) = futures_util::join!(
        import_from_connect(pool, settings, connect, mtp, events),
        fetch_weight(pool, connect)
    );
    if let Ok(1..) = activities {
        events.emit(BackendEvent::ActivitiesAdded);
    }

    if let (Err(_), Err(e)) = (&activities, &weight) {
        error!("Error adding measures: {e}");
        return;
    }
    if let Ok(1..) = store_weight(pool, settings, weight).await {
        events.emit(BackendEvent::BodyMetricsAdded);
    }
}

pub async fn connect_logged_user(connect: &ConnectHandle) -> Result<Option<String>, String> {
    Ok(connect.logged_user())
}

/// Logs into Connect through the frontend prompts; once logged in, syncs the Connect devices and
/// retries the pending uploads. Returns the logged user, `None` if cancelled.
pub async fn connect_login(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    events: &EventSink,
) -> Result<Option<String>, String> {
    connect.prompt_login().await.map_err(|e| e.to_string())?;
    let user = connect.logged_user();

    if user.is_some() {
        get_devices_from_connect(pool, connect, events).await;
        up_to_date_connect(pool, settings, connect).await;
    }

    Ok(user)
}

pub async fn connect_logout(connect: &ConnectHandle) -> Result<(), String> {
    connect.disconnect().await.map_err(|e| e.to_string())
}

pub async fn send_to_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u16,
    serial: &str,
) -> Result<(), String> {
    let res: Result<_, Box<dyn std::error::Error>> = async {
        queue_workout_on_connect(pool, settings, connect, id, serial).await?;

        // Register the pair so later changes (e.g. progressions) get re-sent once plugged by USB
        set_workout_on_device(pool, id, serial, false)
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }
    .await;

    let lang = settings_language(settings);

    // The error isn't Send: turned into a string so the name can be awaited while matching
    let res = res.map_err(|e| e.to_string());
    match res {
        Ok(()) => {
            notify_workout_sent(&workout_name(pool, id).await, serial, lang);
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_workout_send",
            "Error sending workout to device",
        )),
    }
}
