use std::collections::BTreeSet;

use crate::{
    dao::activity::StoredActivities,
    garmin::connect::client::{CalendarItem, CalendarItemType},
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
