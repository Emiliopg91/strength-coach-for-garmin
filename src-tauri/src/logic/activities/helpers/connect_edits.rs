//! Brings into the activities being imported what the user edited on Connect, which no `.fit` file
//! carries: Connect keeps handing the one the watch uploaded.

use std::collections::{BTreeSet, HashMap, HashSet};

use rusqlite_orm::{database::DatabasePool, rusqlite::Connection};
use tauri_plugin_log::log::{error, warn};

use crate::{
    ConnectHandle,
    dao::{activities::Activity, exercises::Exercise},
    garmin::connect::ConnectActivityEdits,
    logic::activities::helpers::import::ParsedFiles,
};

/// Links each parsed activity to its Connect one, looked up by its start when the file did not come
/// from Connect, and fetches the edits made there of every linked activity into
/// `parsed.connect_edits`. Those already stored, which the import skips, are not looked up: a watch
/// can hand the same file every time it is plugged in. Without a logged user, or on any failure, the
/// activities are left as the files have them: the import never fails over Connect.
pub(crate) async fn fetch_connect_edits(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    parsed: &mut ParsedFiles,
) {
    if parsed.activities.is_empty() {
        return;
    }
    if connect.logged_user().is_none() {
        return;
    }

    let dates: Vec<u32> = parsed.activities.iter().map(|a| a.date).collect();
    let stored = pool
        .run_in_connection(async move |conn| Ok(Activity::get_existing_dates(conn, &dates).await?))
        .await
        .unwrap_or_else(|e| {
            error!("Error looking for the activities already stored: {e}");
            HashSet::new()
        });

    let unlinked: Vec<u32> = parsed
        .activities
        .iter()
        .filter(|a| a.connect_id.is_none() && !stored.contains(&a.date))
        .map(|a| a.date)
        .collect();
    if !unlinked.is_empty()
        // Already logged by the client
        && let Ok(ids) = connect.find_connect_activities(&unlinked).await
    {
        for activity in &mut parsed.activities {
            if activity.connect_id.is_none()
                && let Some(id) = ids.get(&activity.date)
            {
                activity.connect_id = Some(id.to_string());
            }
        }
    }

    let linked: Vec<(u32, u64)> = parsed
        .activities
        .iter()
        .filter(|a| !stored.contains(&a.date))
        .filter_map(|a| Some((a.date, a.connect_id.as_deref()?.parse().ok()?)))
        .collect();
    if let Ok(edits) = connect.get_activities_edits(&linked).await {
        parsed.connect_edits = edits;
    }
}

/// Applies over `activity`, as parsed from its file, the `edits` made on Connect: the exercise, reps
/// and weight of each set Connect has, matched by index, plus the notes and effort. An unnamed
/// activity recorded with GPS is named after its place. Only what
/// Connect gives replaces what the file has, and an exercise not in the catalog is kept as parsed.
pub(crate) async fn apply_connect_edits(
    conn: &Connection,
    activity: &mut Activity,
    edits: &ConnectActivityEdits,
) -> rusqlite_orm::errors::Result<()> {
    let pairs: BTreeSet<(String, String)> = edits
        .sets
        .iter()
        .map(|set| (set.category.clone(), set.name.clone().unwrap_or_default()))
        .collect();
    let keys: HashMap<(String, String), (u16, u16)> =
        Exercise::get_keys_by_names(conn, &pairs).await?;

    for set in &edits.sets {
        let Some(step) = activity
            .steps
            .iter_mut()
            .find(|step| u16::from(step.idx) == set.idx)
        else {
            warn!(
                "Set {} of activity {} is on Connect but not in its file",
                set.idx, activity.date
            );
            continue;
        };

        let pair = (set.category.clone(), set.name.clone().unwrap_or_default());
        match keys.get(&pair) {
            Some(&(ex_cat, ex_id)) => {
                step.ex_cat = Some(ex_cat);
                step.ex_id = Some(ex_id);
            }
            None => warn!(
                "Exercise {}/{} of set {} of activity {} not in the catalog, kept as parsed",
                pair.0, pair.1, set.idx, activity.date
            ),
        }
        if let Some(reps) = set.reps {
            step.reps = Some(reps);
        }
        if let Some(weight) = set.weight {
            step.weight = Some(weight);
        }
    }

    // Same activities the geolocation would name later, which then has nothing left to look up
    if let Some(location) = &edits.location
        && activity.name.is_empty()
        && activity
            .data
            .as_ref()
            .is_some_and(|data| data.coordinates.is_some())
    {
        activity.name = location.clone();
    }
    if let Some(notes) = &edits.notes {
        activity.notes = Some(notes.clone());
    }
    if let Some(rpe) = edits.rpe {
        activity.rpe = Some(rpe);
    }
    if let Some(feeling) = edits.feeling {
        activity.feeling = Some(feeling);
    }
    Ok(())
}
