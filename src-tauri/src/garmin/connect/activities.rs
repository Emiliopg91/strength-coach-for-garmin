use std::{
    collections::{BTreeSet, HashMap},
    io::{Cursor, Read},
};

use bytes::Bytes;
use chrono::{Days, Local, NaiveDate, TimeZone, Utc};
use futures_util::stream::{self, StreamExt};
use tauri_plugin_log::log::{info, warn};

use super::{ConnectClient, DOWNLOAD_CONCURRENCY, log_error, with_retry};
use crate::{
    fit::FitFile,
    garmin::{
        DownloadedFiles,
        connect::{
            client::{
                ActivityDetails, ActivityEffortSummary, ActivityEffortUpdate, ActivitySummary,
                ExerciseSetType, ExerciseSets, GarminClient, GarminError,
            },
            errors::{ConnectError, Result},
        },
    },
};

const ACTIVITY_SEARCH_STEP: u32 = 1000;
const RECENT_DAYS: u64 = 15;

/// Days to search for the activities started at `timestamps`: their UTC days widened by one on
/// each side, so the timezone Connect reads them in cannot leave any out. `None` if there are none.
pub fn activity_search_range(timestamps: &BTreeSet<u32>) -> Option<(NaiveDate, NaiveDate)> {
    let day = |timestamp: u32| {
        Utc.timestamp_opt(i64::from(timestamp), 0)
            .single()
            .map(|date| date.date_naive())
    };
    let from = day(*timestamps.first()?)?.pred_opt()?;
    let to = day(*timestamps.last()?)?.succ_opt()?;
    Some((from, to))
}

/// Takes out of `pending` the activities of `page` that started at one of its timestamps, and
/// returns the place name Connect gives each of them that has one.
pub fn take_activity_locations(
    page: &[ActivitySummary],
    pending: &mut BTreeSet<u32>,
) -> Vec<(u32, String)> {
    take_started_activities(page, pending)
        .into_iter()
        .filter_map(|(start, activity)| {
            let name = activity.location_name.as_deref()?.trim();
            (!name.is_empty()).then(|| (start, name.to_string()))
        })
        .collect()
}

/// Takes out of `pending` the activities of `page` that started at one of its timestamps, and
/// returns each of them with its start.
fn take_started_activities<'a>(
    page: &'a [ActivitySummary],
    pending: &mut BTreeSet<u32>,
) -> Vec<(u32, &'a ActivitySummary)> {
    page.iter()
        .filter_map(|activity| {
            let start = activity.start()?;
            pending.remove(&start).then_some((start, activity))
        })
        .collect()
}

/// What Connect knows of an activity that the original `.fit` file it hands does not carry: what the
/// user may have edited after the upload and the name of its place. `None` fields were not given by Connect.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConnectActivityEdits {
    pub notes: Option<String>,
    /// Name of the place where it started
    pub location: Option<String>,
    /// App scale, 1-10
    pub rpe: Option<u8>,
    /// App scale, 0-4
    pub feeling: Option<u8>,
    pub sets: Vec<ConnectSetEdit>,
}

/// A set of a strength activity as Connect has it.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectSetEdit {
    /// Index of the `set` message in the `.fit` file, which is the local set index
    pub idx: u16,
    /// Exercise category name, such as `BENCH_PRESS`
    pub category: String,
    /// Exercise name, such as `BARBELL_BENCH_PRESS`; `None` for the generic one of the category
    pub name: Option<String>,
    pub reps: Option<u16>,
    /// In tenths of a kg
    pub weight: Option<u16>,
}

/// Edits of an activity from its Connect details and exercise sets, either of which may be missing.
/// Only the active sets tied to a `.fit` set count, each with the exercise Connect deems likeliest
/// (a user pick is the only one, at 100). Effort comes in the FIT scale, as the parser reads it.
pub fn activity_edits(
    details: Option<&ActivityDetails>,
    sets: Option<&ExerciseSets>,
) -> ConnectActivityEdits {
    let summary = details.and_then(|d| d.summary_dto.as_ref());
    let effort = |field: &str, scale: f64| {
        summary
            .and_then(|s| s.get(field))
            .and_then(|v| v.as_f64())
            .filter(|v| *v >= 0.0)
            .and_then(|v| u8::try_from((v / scale) as u64).ok())
    };

    let sets = sets
        .map(|sets| {
            sets.exercise_sets
                .iter()
                .filter(|set| set.set_type == ExerciseSetType::Active)
                .filter_map(|set| {
                    let exercise = set
                        .exercises
                        .iter()
                        .max_by(|a, b| a.probability.total_cmp(&b.probability))?;
                    Some(ConnectSetEdit {
                        idx: set.message_index?,
                        category: exercise.category.clone(),
                        name: exercise.name.clone().filter(|name| !name.is_empty()),
                        reps: set.repetition_count,
                        // Grams
                        weight: set
                            .weight
                            .and_then(|grams| u16::try_from((grams / 100.0).round() as i64).ok()),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    ConnectActivityEdits {
        notes: details
            .and_then(|d| d.description.clone())
            .filter(|notes| !notes.trim().is_empty()),
        location: details
            .and_then(|d| d.location_name.as_deref())
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string),
        rpe: effort("directWorkoutRpe", 10.0),
        feeling: effort("directWorkoutFeel", 25.0),
        sets,
    }
}

/// An edit of the effort of an activity, in the app's scale (RPE 1-10, feeling 0-4); `None` clears
/// the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityEffort {
    Rpe(Option<u8>),
    Feeling(Option<u8>),
}

/// Summary that sets `efforts` in Connect, in the same scale as the FIT activity message.
pub fn effort_summary(efforts: &[ActivityEffort]) -> ActivityEffortSummary {
    let mut summary = ActivityEffortSummary::default();
    for effort in efforts {
        match effort {
            ActivityEffort::Rpe(rpe) => summary.direct_workout_rpe = Some(rpe.map(|r| r * 10)),
            ActivityEffort::Feeling(feeling) => {
                summary.direct_workout_feel = Some(feeling.map(|f| f * 25))
            }
        }
    }
    summary
}

impl ConnectClient {
    /// Lists the activities of the last `RECENT_DAYS` days, which fit in a single page.
    pub async fn list_recent_activities(&self) -> Result<Vec<ActivitySummary>> {
        info!("Listing recent activities...");

        let client = self.api_client().await?;

        let to = Local::now().date_naive();
        let from = to - Days::new(RECENT_DAYS);
        let activities = with_retry(|| client.search_activities(from, to, ACTIVITY_SEARCH_STEP, 0))
            .await
            .map_err(|e| {
                log_error(
                    "Error fetching activities",
                    ConnectError::FetchActivities(e),
                )
            })?;
        info!("Listed {} recent activities.", activities.len());

        Ok(activities)
    }

    /// Downloads into memory the `.fit` files of the activities with the given ids. Those that fail
    /// don't stop the others; those no longer on Connect are skipped.
    pub async fn download_activities(&self, ids: &[u64]) -> Result<DownloadedFiles> {
        if ids.is_empty() {
            info!("Activities up to date");
            return Ok(DownloadedFiles::default());
        }

        let client = self.api_client().await?;

        info!("Downloading {} activities...", ids.len());
        let results: Vec<(u64, Result<Vec<FitFile>>)> = stream::iter(ids.iter().copied())
            .map(|id| {
                let client = &client;
                async move { (id, Self::download_activity(client, id).await) }
            })
            .buffer_unordered(DOWNLOAD_CONCURRENCY)
            .collect()
            .await;

        // Failures are already logged
        let mut downloaded = DownloadedFiles::default();
        for (id, result) in results {
            match result {
                Ok(files) => downloaded.files.extend(files),
                Err(ConnectError::DownloadActivity(_, GarminError::NotFound(_))) => {}
                Err(_) => downloaded.failed.push(id.to_string()),
            }
        }
        info!(
            "Downloaded {} of {} activities.",
            ids.len() - downloaded.failed.len(),
            ids.len()
        );

        Ok(downloaded)
    }

    /// Id of the Connect activity that started at `timestamp`, or `None` when
    /// Connect does not have it (yet, if the device has not synced it). Matched on the UTC start,
    /// so the timezone the activity was recorded in does not matter.
    pub async fn find_connect_activity(&self, timestamp: u32) -> Result<Option<u64>> {
        Ok(self
            .find_connect_activities(&[timestamp])
            .await?
            .remove(&timestamp))
    }

    /// Details of the activity `id`.
    async fn fetch_activity(&self, id: u64) -> Result<ActivityDetails> {
        let client = self.api_client().await?;
        with_retry(|| client.get_activity(id)).await.map_err(|e| {
            log_error(
                "Error fetching activity",
                ConnectError::FetchActivity(id, e),
            )
        })
    }

    /// Notes (description) of the activity `id`.
    pub async fn get_activity_notes(&self, id: u64) -> Result<Option<String>> {
        info!("Fetching notes of activity {}...", id);

        let activity = self.fetch_activity(id).await?;
        info!("Fetched notes of activity {}.", id);

        Ok(activity.description.filter(|notes| !notes.is_empty()))
    }

    /// Place names Connect gives the activities started at any of `timestamps`, as activities are
    /// keyed by their start. The activities of the days they span are listed newest first, a page
    /// at a time, until every one is found or the oldest is passed, so it usually takes a single
    /// request. Those Connect does not have, or has no place for, are left out.
    pub async fn find_activity_locations(
        &self,
        timestamps: &[u32],
    ) -> Result<HashMap<u32, String>> {
        let found: Vec<ActivitySummary> = self
            .find_started_activities(timestamps, "location")
            .await?
            .into_iter()
            .map(|(_, activity)| activity)
            .collect();
        let mut pending: BTreeSet<u32> = timestamps.iter().copied().collect();
        let locations: HashMap<u32, String> = take_activity_locations(&found, &mut pending)
            .into_iter()
            .collect();
        info!("Found the location of {} activities.", locations.len());

        Ok(locations)
    }

    /// Ids of the Connect activities started at any of `timestamps`, looked up like
    /// `find_activity_locations`. Those Connect does not have (yet) are left out.
    pub async fn find_connect_activities(&self, timestamps: &[u32]) -> Result<HashMap<u32, u64>> {
        let found = self
            .find_started_activities(timestamps, "Connect id")
            .await?;
        let ids: HashMap<u32, u64> = found
            .into_iter()
            .map(|(start, activity)| (start, activity.activity_id))
            .collect();
        info!(
            "Found {} of {} activities in Connect.",
            ids.len(),
            timestamps.len()
        );

        Ok(ids)
    }

    /// The Connect activities started at any of `timestamps`, by start. The activities of the days
    /// they span are listed newest first, a page at a time, until every one is found or the oldest
    /// is passed. `what` names what they are looked up for, in the log.
    async fn find_started_activities(
        &self,
        timestamps: &[u32],
        what: &str,
    ) -> Result<Vec<(u32, ActivitySummary)>> {
        let mut pending: BTreeSet<u32> = timestamps.iter().copied().collect();
        let (Some(&oldest), Some((from, to))) = (pending.first(), activity_search_range(&pending))
        else {
            return Ok(Vec::new());
        };
        info!(
            "Looking for the {} of {} activities from {} to {}...",
            what,
            pending.len(),
            from,
            to
        );

        let client = self.api_client().await?;
        let mut found = Vec::new();
        let mut start = 0;
        loop {
            let page =
                with_retry(|| client.search_activities(from, to, ACTIVITY_SEARCH_STEP, start))
                    .await
                    .map_err(|e| {
                        log_error(
                            "Error fetching activities",
                            ConnectError::FetchActivities(e),
                        )
                    })?;
            found.extend(
                take_started_activities(&page, &mut pending)
                    .into_iter()
                    .map(|(start, activity)| (start, activity.clone())),
            );

            // Newest first: once a page reaches the oldest start, no later page can hold any
            let reached_oldest = page
                .iter()
                .filter_map(|activity| activity.begin_timestamp)
                .min()
                .is_none_or(|begin| begin / 1000 <= u64::from(oldest));
            if pending.is_empty() || reached_oldest {
                break;
            }
            start += page.len() as u32;
        }

        Ok(found)
    }

    /// What the user edited on Connect of each of the `activities`, `(start, Connect id)` pairs, by
    /// start. Details and sets are fetched apart, so a non-strength activity, which has no sets,
    /// still brings its notes and effort. Failures are logged and leave that part out.
    pub async fn get_activities_edits(
        &self,
        activities: &[(u32, u64)],
    ) -> Result<HashMap<u32, ConnectActivityEdits>> {
        if activities.is_empty() {
            return Ok(HashMap::new());
        }
        info!(
            "Fetching the Connect edits of {} activities...",
            activities.len()
        );

        let client = self.api_client().await?;
        let edits: HashMap<u32, ConnectActivityEdits> = stream::iter(activities.iter().copied())
            .map(|(start, id)| {
                let client = &client;
                async move {
                    let (details, sets) = futures_util::join!(
                        with_retry(|| client.get_activity(id)),
                        with_retry(|| client.get_exercise_sets(id)),
                    );
                    let details = details
                        .inspect_err(|e| warn!("Error fetching activity {}: {}", id, e))
                        .ok();
                    let sets = sets
                        .inspect_err(|e| info!("No exercise sets for activity {}: {}", id, e))
                        .ok();
                    (start, activity_edits(details.as_ref(), sets.as_ref()))
                }
            })
            .buffer_unordered(DOWNLOAD_CONCURRENCY)
            .collect()
            .await;
        info!("Fetched the Connect edits of {} activities.", edits.len());

        Ok(edits)
    }

    /// Uploads the activity `file` to Connect and returns the id of the Connect activity that holds
    /// it: the one created, or the one Connect already had with the same file. `None` when Connect
    /// takes the file but has not processed it yet.
    pub async fn upload_activity(&self, file: &FitFile) -> Result<Option<u64>> {
        info!("Uploading activity {}...", file.name);

        // Connect tells the format by the extension
        let stem = file
            .name
            .rsplit_once('.')
            .map_or(file.name.as_str(), |(stem, _)| stem);
        let file_name = format!("{stem}.fit");

        let client = self.api_client().await?;
        // Retried: a retry after an upload that did reach Connect is rejected as a duplicate,
        // which still gives the id
        let response = with_retry(|| client.upload_activity(&file_name, &file.data))
            .await
            .map_err(|e| {
                log_error(
                    "Error uploading activity",
                    ConnectError::UploadActivity(file.name.clone(), e),
                )
            })?;
        let id = response.activity_id();
        match id {
            Some(id) => info!("Uploaded activity {} as {}.", file.name, id),
            None => info!(
                "Uploaded activity {}, still processed by Connect.",
                file.name
            ),
        }

        Ok(id)
    }

    /// Deletes the activity `id`. An activity already gone counts as deleted.
    pub async fn delete_activity(&self, id: u64) -> Result<()> {
        info!("Deleting activity {}...", id);

        let client = self.api_client().await?;
        // Retried: a retry after a delete that did reach Connect just finds it gone
        match with_retry(|| client.delete_activity(id)).await {
            Ok(()) => info!("Deleted activity {}.", id),
            Err(GarminError::NotFound(_)) => warn!("Activity {} not found, already deleted", id),
            Err(e) => {
                return Err(log_error(
                    "Error deleting activity",
                    ConnectError::DeleteActivity(id, e),
                ));
            }
        }

        Ok(())
    }

    /// Replaces the notes (description) of the activity `id`; empty `notes` clear them.
    pub async fn update_activity_notes(&self, id: u64, notes: &str) -> Result<()> {
        info!("Updating notes of activity {}...", id);

        let client = self.api_client().await?;
        // Retried: it replaces the description, so repeating it is harmless
        with_retry(|| client.update_activity_description(id, notes))
            .await
            .map_err(|e| {
                log_error(
                    "Error updating activity",
                    ConnectError::UpdateActivity(id, e),
                )
            })?;
        info!("Updated notes of activity {}.", id);

        Ok(())
    }

    /// Replaces the perceived effort or the feeling of the activity `id`, or both at once, with
    /// `efforts`. The one not given is left untouched.
    pub async fn update_activity_efforts(&self, id: u64, efforts: &[ActivityEffort]) -> Result<()> {
        info!("Updating {:?} of activity {}...", efforts, id);

        let summary_dto = effort_summary(efforts);
        let body = ActivityEffortUpdate {
            activity_id: id,
            summary_dto,
        };

        let client = self.api_client().await?;
        // Retried: it replaces the value, so repeating it is harmless
        with_retry(|| client.update_activity_effort(&body))
            .await
            .map_err(|e| {
                log_error(
                    "Error updating activity",
                    ConnectError::UpdateActivity(id, e),
                )
            })?;
        info!("Updated {:?} of activity {}.", efforts, id);

        Ok(())
    }

    /// Sets of the strength activity `id`.
    pub async fn get_activity_sets(&self, id: u64) -> Result<ExerciseSets> {
        info!("Fetching exercise sets of activity {}...", id);

        let client = self.api_client().await?;
        let sets = with_retry(|| client.get_exercise_sets(id))
            .await
            .map_err(|e| {
                log_error(
                    "Error fetching exercise sets",
                    ConnectError::FetchExerciseSets(id, e),
                )
            })?;
        info!(
            "Fetched {} exercise sets of activity {}.",
            sets.exercise_sets.len(),
            id
        );

        Ok(sets)
    }

    /// Replaces every set of the strength activity `sets.activity_id` with `sets`. Fields left out
    /// of `sets` (such as start times or velocity metrics) are lost on Connect.
    pub async fn update_activity_sets(&self, sets: &ExerciseSets) -> Result<()> {
        let id = sets.activity_id;
        info!("Updating exercise sets of activity {}...", id);

        let client = self.api_client().await?;
        // Retried: it replaces the whole list, so repeating it is harmless
        with_retry(|| client.update_exercise_sets(sets))
            .await
            .map_err(|e| {
                log_error(
                    "Error updating exercise sets",
                    ConnectError::UpdateExerciseSets(id, e),
                )
            })?;
        info!("Updated exercise sets of activity {}.", id);

        Ok(())
    }

    async fn download_activity(client: &GarminClient, id: u64) -> Result<Vec<FitFile>> {
        info!("Downloading activity {}...", id);
        let path = format!("/download-service/files/activity/{}", id);
        let zipped = with_retry(|| client.download(&path)).await.map_err(|e| {
            log_error(
                "Error downloading activity",
                ConnectError::DownloadActivity(id, e),
            )
        })?;

        tokio::task::spawn_blocking(move || Self::extract_activity(id, zipped))
            .await
            .map_err(|e| {
                log_error(
                    "Error joining extraction task",
                    ConnectError::ExtractTask(id, e),
                )
            })?
    }

    /// Extracts into memory the `.fit` files of the archive Connect serves an activity as.
    fn extract_activity(id: u64, zipped: Bytes) -> Result<Vec<FitFile>> {
        let mut archive = zip::ZipArchive::new(Cursor::new(zipped)).map_err(|e| {
            log_error(
                "Error opening activity archive",
                ConnectError::UnzipActivity(id, e),
            )
        })?;
        let mut files = Vec::new();
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| {
                log_error(
                    "Error reading activity archive entry",
                    ConnectError::UnzipActivity(id, e),
                )
            })?;
            let Some(file_name) = entry
                .enclosed_name()
                .and_then(|p| p.file_name().map(|n| n.to_owned()))
            else {
                continue;
            };

            if !file_name
                .to_string_lossy()
                .to_ascii_lowercase()
                .ends_with(".fit")
            {
                continue;
            }

            let mut fit = Vec::with_capacity(entry.size() as usize);
            entry.read_to_end(&mut fit).map_err(|e| {
                log_error(
                    "Error extracting activity",
                    ConnectError::ExtractActivity(id, e),
                )
            })?;
            files.push(FitFile::new(file_name.to_string_lossy(), fit).with_activity_id(id));
        }

        Ok(files)
    }
}
