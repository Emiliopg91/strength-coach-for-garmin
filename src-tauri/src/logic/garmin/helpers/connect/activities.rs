use std::collections::{BTreeSet, HashMap};

use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info};

use crate::{
    ConnectHandle,
    dao::{
        activity::{Activity, StoredActivities},
        activity_device::ActivityDevice,
        activity_step::ActivityStep,
        exercise::Exercise,
        workout_step::StepType,
    },
    dto::activities::ActivityStepDto,
    garmin::connect::{
        ActivityEffort,
        client::{
            CalendarItem, CalendarItemType, ExerciseCandidate, ExerciseSet, ExerciseSetType,
            ExerciseSets,
        },
    },
    utils::constants,
};

/// Ids of the Connect activities to download: those of the calendar not `stored` yet and those in
/// `pending`, whose download failed before, as the calendar only covers the last days.
///
/// An activity is stored if either its id or its start is: those imported from a watch may not be
/// linked to Connect yet, and the start the calendar gives doesn't always match the stored one.
pub(crate) fn activities_to_download(
    calendar: &[CalendarItem],
    pending: &[String],
    stored: &StoredActivities,
) -> Vec<u64> {
    let ids: BTreeSet<u64> = calendar
        .iter()
        .filter(|item| {
            item.item_type == CalendarItemType::Activity
                && item
                    .start_timestamp_local
                    .is_some_and(|start| !stored.dates.contains(&start))
        })
        .filter_map(|item| item.id)
        .chain(pending.iter().filter_map(|id| id.parse().ok()))
        .collect();

    ids.difference(&stored.connect_ids).copied().collect()
}

/// Serializes the edits sent to Connect, so they land in order and none of them is lost.
static ACTIVITY_EDIT_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Sends the queued edits of the activity at `timestamp` to Connect, if a user is logged in;
/// otherwise they stay queued for the next login. Runs after the local save, so failures are only
/// logged, leaving the edits queued.
pub(crate) async fn sync_activity_edits_connect(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    timestamp: u32,
) {
    if connect.logged_user().is_none() {
        return;
    }
    if let Err(e) = push_activity_connect(pool, connect, timestamp).await {
        error!("Error sending the edits of activity {timestamp} to Connect: {e}");
    }
}

/// Sends the activities queued for Connect, if a user is logged in. Failures are only logged, as
/// they stay queued for the next attempt.
pub(super) async fn push_pending_activities_connect(pool: &DatabasePool, connect: &ConnectHandle) {
    if connect.logged_user().is_none() {
        return;
    }
    let pending = match pool
        .run_in_connection(async move |conn| {
            Ok(ActivityDevice::get_pending(conn, constants::CONNECT_DEVICE_SERIAL).await?)
        })
        .await
    {
        Ok(pending) => pending,
        Err(e) => {
            error!("Error fetching activities pending of upload to Connect: {e}");
            return;
        }
    };
    if pending.is_empty() {
        return;
    }

    info!(
        "Sending the edits of {} activities to Connect",
        pending.len()
    );
    for timestamp in pending {
        if let Err(e) = push_activity_connect(pool, connect, timestamp).await {
            error!("Error sending the edits of activity {timestamp} to Connect: {e}");
        }
    }
}

/// Replaces the sets, notes, perceived effort and feeling of the Connect activity linked to the
/// activity at `timestamp` with the local ones, then takes it off the Connect queue. Connect-only
/// data of the sets (start times, velocity metrics) is lost.
async fn push_activity_connect(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    timestamp: u32,
) -> Result<(), String> {
    let loaded = pool
        .run_in_connection(async move |conn| {
            let Some(connect_id) = Activity::get_connect_id(conn, timestamp).await? else {
                return Ok(None);
            };
            let sets: Vec<ActivityStepDto> =
                ActivityStep::get_by_activities(conn, &[timestamp.into()])
                    .await?
                    .iter()
                    .map(ActivityStepDto::from)
                    .collect();

            let keys: BTreeSet<(u16, u16)> =
                sets.iter().filter_map(|s| s.ex_cat.zip(s.ex_id)).collect();
            let names: HashMap<(u16, u16), (String, String)> =
                Exercise::get_by_keys_with_category(conn, &keys)
                    .await?
                    .into_iter()
                    .filter_map(|(key, exercise)| {
                        Some((key, (exercise.exercise_category?.name, exercise.name)))
                    })
                    .collect();

            // Never wipe the sets on Connect
            let sets = (!sets.is_empty()).then(|| build_exercise_sets(connect_id, &sets, &names));
            let notes = Activity::get_notes(conn, timestamp).await?;
            let efforts = [
                ActivityEffort::Rpe(Activity::get_rpe(conn, timestamp).await?),
                ActivityEffort::Feeling(Activity::get_feeling(conn, timestamp).await?),
            ];
            Ok(Some((connect_id, sets, notes, efforts)))
        })
        .await
        .map_err(|e| e.to_string())?;

    // Not on Connect yet: kept queued until it is linked
    let Some((id, sets, notes, efforts)) = loaded else {
        return Ok(());
    };

    {
        let _guard = ACTIVITY_EDIT_LOCK.lock().await;
        if let Some(sets) = &sets {
            connect
                .update_activity_sets(sets)
                .await
                .map_err(|e| e.to_string())?;
        }
        connect
            .update_activity_notes(id, notes.as_deref().unwrap_or_default())
            .await
            .map_err(|e| e.to_string())?;
        for effort in efforts {
            connect
                .update_activity_effort(id, effort)
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    pool.run_in_connection(async move |conn| {
        Ok(
            ActivityDevice::clear_pending(conn, timestamp, constants::CONNECT_DEVICE_SERIAL)
                .await?,
        )
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Builds the whole set list of the Connect activity `id` from the local `steps`, as a replacement
/// of what Connect has. `names` maps each exercise key to its Connect category and exercise names.
pub(crate) fn build_exercise_sets(
    id: u64,
    steps: &[ActivityStepDto],
    names: &HashMap<(u16, u16), (String, String)>,
) -> ExerciseSets {
    let mut steps: Vec<&ActivityStepDto> = steps.iter().collect();
    steps.sort_by_key(|s| s.idx);

    let exercise_sets = steps
        .into_iter()
        .map(|step| {
            let duration = step.duration.map(f64::from);
            let message_index = Some(step.idx as u16);
            if step.kind == StepType::Rest {
                return ExerciseSet {
                    exercises: vec![],
                    duration,
                    repetition_count: None,
                    weight: None,
                    set_type: ExerciseSetType::Rest,
                    start_time: None,
                    wkt_step_index: None,
                    message_index,
                    extra: Default::default(),
                };
            }
            let exercises = step
                .ex_cat
                .zip(step.ex_id)
                .and_then(|key| names.get(&key))
                .map(|(category, name)| ExerciseCandidate {
                    category: category.clone(),
                    // Generic exercises go without name, just with their category
                    name: Some(name.clone()).filter(|name| !name.is_empty()),
                    probability: 100_f64,
                })
                .into_iter()
                .collect();
            ExerciseSet {
                exercises,
                duration,
                repetition_count: step.reps,
                // Stored in kg, Connect expects grams
                weight: step.weight.map(|v| (v as f64 * 1000.0).round()),
                set_type: ExerciseSetType::Active,
                start_time: None,
                wkt_step_index: None,
                message_index,
                extra: Default::default(),
            }
        })
        .collect();

    ExerciseSets {
        activity_id: id,
        exercise_sets,
        extra: Default::default(),
    }
}

/// Sends `effort`, just stored in the activity at `timestamp`, to Connect. If it can't be sent now
/// (no logged user, not linked to Connect yet or a failure), the activity is queued for the next
/// attempt.
pub(crate) async fn sync_activity_effort(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    timestamp: u32,
    effort: ActivityEffort,
) {
    if let Err(e) = send_activity_effort(pool, connect, timestamp, effort).await {
        info!("Queueing the edits of activity {timestamp} for Connect: {e}");
        let res = pool
            .run_in_connection(async move |conn| {
                let connect = [constants::CONNECT_DEVICE_SERIAL.to_string()];
                Ok(ActivityDevice::set_pending(conn, timestamp, &connect).await?)
            })
            .await;
        if let Err(e) = res {
            error!("Error queueing activity {timestamp} for Connect: {e}");
        }
    }
}

async fn send_activity_effort(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    timestamp: u32,
    effort: ActivityEffort,
) -> Result<(), String> {
    if connect.logged_user().is_none() {
        return Err("no logged user".to_string());
    }
    let id = pool
        .run_in_connection(async move |conn| Ok(Activity::get_connect_id(conn, timestamp).await?))
        .await
        .map_err(|e| e.to_string())?
        .ok_or("not linked yet")?;

    let _guard = ACTIVITY_EDIT_LOCK.lock().await;
    connect
        .update_activity_effort(id, effort)
        .await
        .map_err(|e| e.to_string())
}
