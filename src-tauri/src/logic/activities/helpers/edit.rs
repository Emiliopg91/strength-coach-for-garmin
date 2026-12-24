use std::{collections::HashSet, path::PathBuf};

use chrono::{Local, TimeZone};
use rusqlite_orm::{
    database::DatabasePool,
    errors::DatabaseError,
    rusqlite::{Connection, Transaction},
};

use crate::utils::weight::from_kg;
use crate::{
    ConnectHandle,
    dao::{
        activity::{Activity, ActivityRepository},
        activity_device::ActivityDevice,
        activity_step::ActivityStep,
        device::Device,
        user::WeightUnit,
    },
    dto::activities::ActivityUpdate,
    fit::writer::FitWriter,
    garmin::connect::ActivityEffort,
    logic::{
        exercises::helpers::progressions::{
            progression_suggestions, progression_suggestions_among,
        },
        safe_file_name,
        workouts::helpers::plate_notes::refresh_loads,
    },
    utils::{constants, translations::Languages},
};

/// Looks up in Connect the activity at `timestamp` and stores its id, if a user is logged in.
pub(in crate::logic::activities) async fn retrieve_activity_connect_id(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    timestamp: u32,
) {
    if connect.logged_user().is_some()
        && let Ok(Some(id)) = connect.find_connect_activity(timestamp).await
    {
        let _ = pool
            .run_in_connection(async move |conn| {
                Ok(Activity::set_connect_id(conn, timestamp, id).await?)
            })
            .await;
    }
}

/// File name for an exported activity: its local date followed by its name.
pub(crate) fn activity_file_name(timestamp: u32, name: &str) -> String {
    let date = Local
        .timestamp_opt(timestamp as i64, 0)
        .unwrap()
        .format("%Y-%m-%d");
    let name = safe_file_name(name);

    if name.is_empty() {
        format!("{date}.fit")
    } else {
        format!("{date} {name}.fit")
    }
}

/// Encodes the stored activity as a FIT file at `path`.
pub(crate) async fn write_activity_fit(
    pool: &DatabasePool,
    timestamp: u32,
    path: PathBuf,
    lang: Languages,
    weight_unit: WeightUnit,
) -> Result<(), String> {
    let activity = pool
        .run_in_connection(async move |conn| Ok(Activity::get_full(conn, timestamp).await?))
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Activity {timestamp} not found"))?;

    // Encoding and writing the file is blocking work too
    tokio::task::spawn_blocking(move || {
        FitWriter::from(&activity)
            .write(path, lang, weight_unit)
            .map_err(|e| e.to_string())
    })
    .await
    .expect("FIT writing task panicked")
}

/// Queues the edited activity at `timestamp` for the only places its edits go: Connect, when it is
/// linked to a Connect activity, and the device that recorded it.
pub(crate) async fn queue_activity_edit(
    conn: &Connection,
    timestamp: u32,
) -> rusqlite_orm::errors::Result<()> {
    let Some(activity) = ActivityRepository::select_by_id_in(conn, timestamp).await? else {
        return Ok(());
    };
    let mut devices = Vec::new();
    if activity.connect_id.is_some() {
        devices.push(constants::CONNECT_DEVICE_SERIAL.to_string());
    }
    // Even one not used over USB yet, so a later plug gets the file. Only a registered device, as
    // the entry references it
    if let Some(serial) = activity.device
        && serial != constants::CONNECT_DEVICE_SERIAL
        && Device::get(conn, &serial).await?.is_some()
    {
        devices.push(serial);
    }
    ActivityDevice::set_pending(conn, timestamp, &devices).await
}

/// Stores `effort` in the activity at `timestamp` and returns whether it has to be sent to Connect
/// now: not if it is unchanged, nor if it can't be sent, because Connect isn't `available` or the
/// activity isn't linked to it yet. Then it is queued for Connect along with the change, instead of
/// by a background task whose write could break into the transaction of the next edit.
pub(crate) async fn apply_activity_effort(
    conn: &mut Connection,
    timestamp: u32,
    effort: ActivityEffort,
    available: bool,
) -> rusqlite_orm::errors::Result<bool> {
    let stored = match effort {
        ActivityEffort::Rpe(_) => ActivityEffort::Rpe(Activity::get_rpe(conn, timestamp).await?),
        ActivityEffort::Feeling(_) => {
            ActivityEffort::Feeling(Activity::get_feeling(conn, timestamp).await?)
        }
    };
    if stored == effort {
        return Ok(false);
    }
    let send = available && Activity::get_connect_id(conn, timestamp).await?.is_some();

    // Opened after the reads: a transaction that starts by writing waits for its turn, but one that
    // has read before fails if another one commits in between
    let tx = conn
        .transaction()
        .map_err(|e| DatabaseError::Transaction(Box::new(e)))?;
    let updated = match effort {
        ActivityEffort::Rpe(rpe) => Activity::set_rpe(&tx, timestamp, rpe).await?,
        ActivityEffort::Feeling(feeling) => Activity::set_feeling(&tx, timestamp, feeling).await?,
    };
    // No rows updated when there is no such activity
    if updated > 0 && !send {
        let connect = [constants::CONNECT_DEVICE_SERIAL.to_string()];
        ActivityDevice::set_pending(&tx, timestamp, &connect).await?;
    }
    tx.commit()
        .map_err(|e| DatabaseError::Transaction(Box::new(e)))?;
    Ok(updated > 0 && send)
}

/// Outcome of `apply_activity_sets`.
pub(crate) struct AppliedActivityChanges {
    /// Whether the edited activity now holds a new personal record.
    pub new_prs: bool,
    /// Whether some exercise of the activity got a new progression suggestion.
    pub newly_suggested: bool,
    /// Whether any exercise has a progression suggestion pending.
    pub any_progression: bool,
    /// Workouts whose percentage loads changed with the edited sets.
    pub refreshed_workouts: Vec<u16>,
    /// Whether the activity was queued for Connect and its device, as its sets or notes changed.
    pub queued: bool,
}

/// Outcome of `apply_hide_stats` and `apply_delete_activity`.
pub(crate) struct AppliedStatsChange {
    /// Whether any exercise has a progression suggestion pending.
    pub any_progression: bool,
    /// Workouts whose percentage loads, or the notes that depend on them, changed as the activity's
    /// sets left or joined the stats.
    pub refreshed_workouts: Vec<u16>,
}

/// Sets whether the activity at `timestamp` is left out of the stats and recomputes what its
/// exercises derive from their sets: records, percentage loads and progression suggestions.
/// `None` when it already had that value or there is no such activity.
pub(in crate::logic::activities) async fn apply_hide_stats(
    tx: &Transaction<'_>,
    timestamp: u32,
    hide: bool,
) -> rusqlite_orm::errors::Result<Option<AppliedStatsChange>> {
    if Activity::get_hide_stats(tx, timestamp)
        .await?
        .is_none_or(|h| h == hide)
    {
        return Ok(None);
    }
    Activity::set_hide_stats(tx, timestamp, hide).await?;

    let exercises: HashSet<(u16, u16)> = ActivityStep::get_by_activities(tx, &[timestamp.into()])
        .await?
        .iter()
        .filter_map(|s| s.ex_cat.zip(s.ex_id))
        .collect();
    ActivityStep::update_prs(tx, &exercises, &[]).await?;
    ActivityStep::update_percentages(tx, &exercises).await?;
    let refreshed_workouts = refresh_loads(tx, Some(&exercises)).await?;

    Ok(Some(AppliedStatsChange {
        any_progression: !progression_suggestions(tx).await?.is_empty(),
        refreshed_workouts,
    }))
}

/// Deletes the activity at `timestamp` and recomputes what its exercises derived from its sets:
/// records, intensities, performances, percentage loads and progression suggestions. `None` when there is no such activity.
pub(in crate::logic::activities) async fn apply_delete_activity(
    tx: &Transaction<'_>,
    timestamp: u32,
) -> rusqlite_orm::errors::Result<Option<AppliedStatsChange>> {
    let exercises: HashSet<(u16, u16)> = ActivityStep::get_by_activities(tx, &[timestamp.into()])
        .await?
        .iter()
        .filter_map(|s| s.ex_cat.zip(s.ex_id))
        .collect();
    if Activity::delete(tx, timestamp).await? == 0 {
        return Ok(None);
    }

    ActivityStep::update_prs(tx, &exercises, &[]).await?;
    ActivityStep::update_percentages(tx, &exercises).await?;
    let refreshed_workouts = refresh_loads(tx, Some(&exercises)).await?;

    Ok(Some(AppliedStatsChange {
        any_progression: !progression_suggestions(tx).await?.is_empty(),
        refreshed_workouts,
    }))
}

/// Stores the edited `notes` of the activity at `timestamp` (blank ones clear them). Returns the
/// stored notes when they changed (`Some(None)` when cleared), `None` when they were already those
/// or there is no such activity.
pub(crate) async fn update_activity_notes(
    conn: &Connection,
    timestamp: u32,
    notes: Option<&str>,
) -> rusqlite_orm::errors::Result<Option<Option<String>>> {
    let notes = notes.filter(|n| !n.trim().is_empty());
    if Activity::get_notes(conn, timestamp).await?.as_deref() == notes {
        return Ok(None);
    }

    // No rows updated when there is no such activity
    let updated = Activity::update_notes(conn, timestamp, notes).await? > 0;
    Ok(updated.then(|| notes.map(str::to_string)))
}

/// Stores the edited notes of the activity at `timestamp`, queueing it for their destinations if
/// they changed. Returns whether they did.
pub(in crate::logic::activities) async fn apply_activity_notes(
    tx: &Transaction<'_>,
    timestamp: u32,
    notes: Option<&str>,
) -> rusqlite_orm::errors::Result<bool> {
    let changed = update_activity_notes(tx, timestamp, notes).await?.is_some();
    if changed {
        queue_activity_edit(tx, timestamp).await?;
    }
    Ok(changed)
}

/// Stores the edited sets of an activity and recomputes the records, intensities and performances of the
/// exercises involved.
pub(in crate::logic::activities) async fn apply_activity_sets(
    tx: &Transaction<'_>,
    details: &ActivityUpdate,
) -> rusqlite_orm::errors::Result<AppliedActivityChanges> {
    let idxs: Vec<u8> = details.sets.iter().map(|s| s.idx).collect();
    let mut exercises = ActivityStep::get_step_exercises(tx, details.timestamp, &idxs).await?;
    exercises.extend(details.sets.iter().filter_map(|s| s.ex_cat.zip(s.ex_id)));

    // Only tells whether a suggestion is new, so a failure just counts as none before
    let suggested_before = progression_suggestions_among(tx, &exercises)
        .await
        .unwrap_or_default();

    for serie in &details.sets {
        ActivityStep::update_set(
            tx,
            details.timestamp,
            serie.idx,
            (serie.ex_cat, serie.ex_id),
            (serie.reps, serie.reps_ref),
            (serie.weight.map(from_kg), serie.weight_ref.map(from_kg)),
        )
        .await?;
    }

    let queued = !details.sets.is_empty();
    if queued {
        queue_activity_edit(tx, details.timestamp).await?;
    }

    let new_prs = ActivityStep::update_prs(tx, &exercises, &[details.timestamp]).await?;
    ActivityStep::update_percentages(tx, &exercises).await?;
    let refreshed_workouts = refresh_loads(tx, Some(&exercises)).await?;

    // Evaluated once: tells both which exercises now progress and whether any does
    let suggested_after = progression_suggestions(tx).await?;
    let newly_suggested = exercises
        .iter()
        .any(|ex| !suggested_before.contains(ex) && suggested_after.contains_key(ex));
    Ok(AppliedActivityChanges {
        new_prs,
        newly_suggested,
        any_progression: !suggested_after.is_empty(),
        refreshed_workouts,
        queued,
    })
}
