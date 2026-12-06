#[allow(dead_code, unused_imports)]
pub mod client;
pub mod errors;

use std::{
    collections::{BTreeSet, HashMap},
    io::{Cursor, Read},
    sync::{Arc, RwLock},
    time::Duration,
};

use bytes::Bytes;
use chrono::{Datelike, Local, NaiveDate, TimeZone, Utc};
use futures_util::{
    future::BoxFuture,
    stream::{self, StreamExt, TryStreamExt},
};
use serde::{Serialize, de::DeserializeOwned};
use tauri_plugin_log::log::{error, info, warn};

use crate::{
    dao::body_metric::BodyMetric,
    fit::FitFile,
    garmin::connect::{
        client::{
            ActivityDetails, ActivityEffortSummary, ActivityEffortUpdate, ActivitySummary,
            CalendarItem, CalendarItemType, DeviceMessage, DeviceSummary, ExerciseSetType,
            ExerciseSets, GarminClient, GarminError, OAuth1Token, OAuth2Token, SsoClient,
            WeightEntry, WeightRange, WorkoutSchedule, WorkoutScheduleExport, WorkoutSummary,
        },
        errors::{ConnectError, Result},
    },
    utils::constants,
};

const KEYRING_EMAIL: &str = "garmin-email";
const KEYRING_OAUTH1: &str = "garmin-oauth1";
const KEYRING_OAUTH2: &str = "garmin-oauth2";

const DOWNLOAD_CONCURRENCY: usize = 6;
const WORKOUT_LIST_STEP: u8 = 100;
const WEIGHT_CHUNK_MONTHS: u32 = 12;
const WEIGHT_EMPTY_CHUNKS_STOP: u32 = 2;
const RETRY_ATTEMPTS: u32 = 4;
const RETRY_BASE_DELAY: Duration = Duration::from_secs(2);
const NETWORK_RETRY_ATTEMPTS: u32 = 2;
const NETWORK_RETRY_DELAY: Duration = Duration::from_millis(500);
const TOKEN_EXPIRY_MARGIN_SECS: i64 = 300;
const CALENDAR_RECENT_DAYS: u64 = 15;
const ACTIVITY_SEARCH_STEP: u32 = 1000;

/// Year and month (1-12) of every calendar page covering the days from `from` to `to`.
pub fn calendar_months(from: NaiveDate, to: NaiveDate) -> Vec<(u16, u8)> {
    let mut months = Vec::new();
    let (mut year, mut month) = (from.year(), from.month());
    while (year, month) <= (to.year(), to.month()) {
        months.push((year as u16, month as u8));
        (year, month) = if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
    }
    months
}

/// Items of the page of `month` that fall between `from` and `to`. A page also holds days of the
/// adjacent months, which are left to their own pages so no item is listed twice.
pub fn calendar_page_items(
    page: Vec<CalendarItem>,
    year: u16,
    month: u8,
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<CalendarItem> {
    page.into_iter()
        .filter(|item| {
            item.date.year() == i32::from(year)
                && item.date.month() == u32::from(month)
                && (from..=to).contains(&item.date)
        })
        .collect()
}

/// Id of the activity of `items` that started at `timestamp`, as activities are keyed by their start.
pub fn connect_activity_id(items: &[CalendarItem], timestamp: u32) -> Option<u64> {
    items
        .iter()
        .find(|item| {
            item.item_type == CalendarItemType::Activity
                && item.start_timestamp_local == Some(timestamp)
        })
        .and_then(|item| item.id)
}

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
            let start = u32::try_from(activity.begin_timestamp? / 1000).ok()?;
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

/// Start of the schedule window that follows `window`, or `None` when `window` holds no workouts
/// (the schedule is assumed to end there) or does not move forward.
pub fn next_schedule_window(window: &WorkoutScheduleExport) -> Option<NaiveDate> {
    if window.workout_schedules.is_empty() || window.end_calendar_date < window.start_calendar_date
    {
        return None;
    }
    window.end_calendar_date.succ_opt()
}

/// Asks the user for the inputs a Garmin Connect login needs. Each future resolves to `None` if
/// the user cancels.
pub trait ConnectPrompter: Send + Sync {
    /// Email and password, with the email of the last attempt and the error it failed with.
    fn credentials(
        &self,
        email: Option<String>,
        error: Option<String>,
    ) -> BoxFuture<'static, Option<(String, String)>>;

    /// MFA verification code, sent through `method` (e.g. `email`).
    fn mfa_code(&self, method: String) -> BoxFuture<'static, Option<String>>;
}

/// An edit of the effort of an activity, in the app's scale (RPE 1-10, feeling 0-4); `None` clears
/// the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityEffort {
    Rpe(Option<u8>),
    Feeling(Option<u8>),
}

/// The logged user and their tokens.
#[derive(Default)]
struct Session {
    email: Option<String>,
    oauth1: Option<OAuth1Token>,
    oauth2: Option<OAuth2Token>,
}

impl Session {
    /// API client for the domain and token of the session, `None` without them.
    fn client(&self) -> Option<GarminClient> {
        Some(GarminClient::new(
            &self.oauth1.as_ref()?.domain,
            self.oauth2.as_ref()?,
        ))
    }
}

pub struct ConnectClient {
    /// Called with the logged user every time it changes.
    on_user_change: Box<dyn Fn(Option<String>) + Send + Sync>,
    prompter: Arc<dyn ConnectPrompter>,
    /// Only locked to read or replace its fields, never across a request
    session: RwLock<Session>,
    /// Held while logging in or out or refreshing the token, so concurrent calls needing it share a
    /// single refresh, or a single login prompt, instead of starting one each
    auth: tokio::sync::Mutex<()>,
}

impl ConnectClient {
    pub fn new(
        on_user_change: impl Fn(Option<String>) + Send + Sync + 'static,
        prompter: impl ConnectPrompter + 'static,
    ) -> Self {
        Self {
            on_user_change: Box::new(on_user_change),
            prompter: Arc::new(prompter),
            session: RwLock::new(Session {
                email: Self::read_keyring(KEYRING_EMAIL).unwrap_or(None),
                oauth1: Self::read_keyring(KEYRING_OAUTH1).unwrap_or(None),
                oauth2: Self::read_keyring(KEYRING_OAUTH2).unwrap_or(None),
            }),
            auth: tokio::sync::Mutex::new(()),
        }
    }

    pub fn logged_user(&self) -> Option<String> {
        self.session.read().unwrap().email.clone()
    }

    pub async fn disconnect(&self) -> Result<()> {
        let _auth = self.auth.lock().await;
        Self::delete_keyring(KEYRING_OAUTH2).await?;
        self.session.write().unwrap().oauth2 = None;
        Self::delete_keyring(KEYRING_OAUTH1).await?;
        self.session.write().unwrap().oauth1 = None;
        Self::delete_keyring(KEYRING_EMAIL).await?;
        self.session.write().unwrap().email = None;

        (self.on_user_change)(None);

        Ok(())
    }

    /// Must be called with `auth` held.
    async fn login(&self, email: &str, password: &str) -> Result<()> {
        info!("Logging in Garmin Connect for user {}...", email);
        let sso = SsoClient::new()
            .map_err(|e| log_error("Error creating SSO client", ConnectError::Login(e)))?;

        let prompter = self.prompter.clone();
        let (oauth1, oauth2) = sso
            .login(
                email,
                password,
                Some(move |method: String| {
                    info!("Garmin Connect requested MFA via {}", method);
                    prompter.mfa_code(method)
                }),
            )
            .await
            .map_err(|e| match e {
                GarminError::MfaCancelled => {
                    warn!("Garmin Connect MFA cancelled by the user");
                    ConnectError::LoginCancelledByUser()
                }
                e => log_error("Error logging in", ConnectError::Login(e)),
            })?;

        Self::write_keyring(KEYRING_EMAIL, &email.to_string()).await?;
        Self::write_keyring(KEYRING_OAUTH1, &oauth1).await?;
        Self::write_keyring(KEYRING_OAUTH2, &oauth2).await?;
        *self.session.write().unwrap() = Session {
            email: Some(email.to_string()),
            oauth1: Some(oauth1),
            oauth2: Some(oauth2),
        };

        info!("Logged in succesfully");
        (self.on_user_change)(Some(email.to_string()));

        Ok(())
    }

    /// Asks for the credentials until the login succeeds or the user cancels.
    pub async fn prompt_login(&self) -> Result<()> {
        let _auth = self.auth.lock().await;
        self.login_with_prompts().await
    }

    /// `prompt_login`, to be called with `auth` held.
    async fn login_with_prompts(&self) -> Result<()> {
        let mut email = self.logged_user();
        let mut error = None;
        loop {
            let Some((entered_email, password)) =
                self.prompter.credentials(email.take(), error.take()).await
            else {
                warn!("Garmin Connect login cancelled by the user");
                return Err(ConnectError::LoginCancelledByUser());
            };

            match self.login(&entered_email, &password).await {
                Ok(()) => return Ok(()),
                Err(e @ ConnectError::LoginCancelledByUser()) => return Err(e),
                // Shown on the next prompt, along with the email to retry with
                Err(e) => {
                    email = Some(entered_email);
                    error = Some(e.to_string());
                }
            }
        }
    }

    /// Gets a new token, asking for a new login if the session was rejected. Must be called with
    /// `auth` held.
    async fn refresh_token(&self) -> Result<()> {
        // Never logged in: the login is only started on demand from the settings
        let oauth1 = self.session.read().unwrap().oauth1.clone();
        let Some(oauth1) = &oauth1 else {
            return Err(ConnectError::LoginRequired());
        };

        info!("Refreshing OAuth2 token...");
        {
            let sso = SsoClient::with_domain(oauth1.domain.clone()).map_err(|e| {
                log_error("Error creating SSO client", ConnectError::OAuthRefresh(e))
            })?;
            match with_retry(|| sso.refresh_oauth2(oauth1)).await {
                Ok(oauth2) => {
                    Self::write_keyring(KEYRING_OAUTH2, &oauth2).await?;
                    self.session.write().unwrap().oauth2 = Some(oauth2);

                    info!("Token refreshed successfully");

                    return Ok(());
                }
                Err(e @ (GarminError::Authentication(_) | GarminError::NotAuthenticated)) => {
                    // OAuth1 token likely expired or revoked: ask for a new login, which
                    // overwrites the stored tokens on success and keeps them if cancelled
                    warn!("Stored Garmin session was rejected ({}), login required", e);
                }
                Err(e) => {
                    return Err(log_error(
                        "Error refreshing OAuth2 token",
                        ConnectError::OAuthRefresh(e),
                    ));
                }
            }
        }

        match self.login_with_prompts().await {
            Ok(_) => Ok(()),
            Err(_) => Err(ConnectError::LoginRequired()),
        }
    }

    /// Downloads into memory the `.fit` files of the activities with the given ids.
    pub async fn download_activities(&self, ids: &[u64]) -> Result<Vec<FitFile>> {
        if ids.is_empty() {
            info!("Activities up to date");
            return Ok(Vec::new());
        }

        let client = self.api_client().await?;

        info!("Downloading {} activities...", ids.len());
        let files: Vec<Vec<FitFile>> = stream::iter(ids.iter().copied())
            .map(|id| Self::download_activity(&client, id))
            .buffer_unordered(DOWNLOAD_CONCURRENCY)
            .try_collect()
            .await?;
        info!("Downloaded {} activities.", ids.len());

        Ok(files.into_iter().flatten().collect())
    }

    /// Lists every device registered to the Connect account.
    pub async fn list_devices(&self) -> Result<Vec<DeviceSummary>> {
        info!("Listing devices...");

        let client = self.api_client().await?;

        let devices = with_retry(|| client.list_devices())
            .await
            .map_err(|e| log_error("Error fetching devices", ConnectError::FetchDevices(e)))?;
        info!("Listed {} devices.", devices.len());

        Ok(devices)
    }

    /// Lists the calendar items of the last `CALENDAR_RECENT_DAYS` days.
    pub async fn list_recent_calendar_items(&self) -> Result<Vec<CalendarItem>> {
        info!("Listing recent calendar items...");

        let client = self.api_client().await?;

        let to = Local::now().date_naive();
        let from = to - chrono::Days::new(CALENDAR_RECENT_DAYS);

        // The months are independent, so they are fetched at once, kept in order
        let pages: Vec<Vec<CalendarItem>> = stream::iter(calendar_months(from, to))
            .map(|(year, month)| {
                let client = &client;
                async move {
                    let page = with_retry(|| client.list_calendar_month(year, month))
                        .await
                        .map_err(|e| {
                            log_error("Error fetching calendar", ConnectError::FetchCalendar(e))
                        })?;
                    Ok::<_, ConnectError>(calendar_page_items(page, year, month, from, to))
                }
            })
            .buffered(DOWNLOAD_CONCURRENCY)
            .try_collect()
            .await?;
        let items: Vec<CalendarItem> = pages.into_iter().flatten().collect();
        info!("Listed {} calendar items.", items.len());

        Ok(items)
    }

    /// Id of the Connect activity that started at `timestamp`, or `None` when
    /// Connect does not have it (yet, if the device has not synced it).
    pub async fn find_connect_activity(&self, timestamp: u32) -> Result<Option<u64>> {
        info!(
            "Looking for the Connect activity started at {}...",
            timestamp
        );

        let date = Local
            .timestamp_opt(i64::from(timestamp), 0)
            .single()
            .ok_or_else(|| {
                log_error(
                    "Error parsing activity timestamp",
                    ConnectError::InvalidTimestamp(timestamp),
                )
            })?
            .date_naive();
        let (year, month) = (date.year() as u16, date.month() as u8);

        let client = self.api_client().await?;
        let page = with_retry(|| client.list_calendar_month(year, month))
            .await
            .map_err(|e| log_error("Error fetching calendar", ConnectError::FetchCalendar(e)))?;

        let id = connect_activity_id(
            &calendar_page_items(page, year, month, date, date),
            timestamp,
        );
        match id {
            Some(id) => info!("Activity {} is Connect activity {}.", timestamp, id),
            None => info!("Activity {} not found in Connect.", timestamp),
        }

        Ok(id)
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

    /// Replaces the perceived effort or the feeling of the activity `id` with `effort`, leaving the
    /// other one untouched.
    pub async fn update_activity_effort(&self, id: u64, effort: ActivityEffort) -> Result<()> {
        info!("Updating {:?} of activity {}...", effort, id);

        // Same scale as the FIT activity message
        let summary_dto = match effort {
            ActivityEffort::Rpe(rpe) => ActivityEffortSummary {
                direct_workout_rpe: Some(rpe.map(|r| r * 10)),
                ..Default::default()
            },
            ActivityEffort::Feeling(feeling) => ActivityEffortSummary {
                direct_workout_feel: Some(feeling.map(|f| f * 25)),
                ..Default::default()
            },
        };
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
        info!("Updated {:?} of activity {}.", effort, id);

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

    /// Replaces every set of the strength activity `sets.activity_id` with `sets`, which should
    /// come from `get_exercise_sets` so the fields not modelled are kept.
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

    /// Lists the workouts scheduled from today on. Connect serves the schedule in windows of a
    /// month, which are walked forward until one comes back empty.
    pub async fn list_scheduled_workouts(&self) -> Result<Vec<WorkoutSchedule>> {
        let today = Local::now().date_naive();
        info!("Listing workouts scheduled from {}...", today);

        let client = self.api_client().await?;

        let mut schedules = Vec::new();
        let mut start = Some(today);
        while let Some(from) = start {
            let window = with_retry(|| client.list_workout_schedules(from))
                .await
                .map_err(|e| {
                    log_error(
                        "Error fetching workout schedules",
                        ConnectError::FetchWorkoutSchedules(e),
                    )
                })?;

            start = next_schedule_window(&window);
            schedules.extend(window.workout_schedules);
        }
        info!("Listed {} scheduled workouts.", schedules.len());

        Ok(schedules)
    }

    /// Schedules the Connect workout `workout_id` on the local day of `timestamp`, a UTC
    /// timestamp in seconds, returning the id of the schedule.
    pub async fn schedule_workout(&self, workout_id: u64, timestamp: u32) -> Result<u64> {
        let date = Local
            .timestamp_opt(i64::from(timestamp), 0)
            .single()
            .ok_or_else(|| {
                log_error(
                    "Error parsing schedule timestamp",
                    ConnectError::InvalidTimestamp(timestamp),
                )
            })?
            .date_naive();
        info!("Scheduling workout {} on {}...", workout_id, date);

        let client = self.api_client().await?;
        // Not retried: a request that timed out after reaching Connect would schedule it twice
        let schedule = client
            .schedule_workout(workout_id, date)
            .await
            .map_err(|e| {
                log_error(
                    "Error scheduling workout",
                    ConnectError::ScheduleWorkout(workout_id, date, e),
                )
            })?;
        info!(
            "Scheduled workout {} on {} with schedule id {}.",
            workout_id, schedule.calendar_date, schedule.workout_schedule_id
        );

        Ok(schedule.workout_schedule_id)
    }

    /// Deletes the workout schedule `schedule_id`. A schedule already gone counts as deleted.
    pub async fn delete_workout_schedule(&self, schedule_id: u64) -> Result<()> {
        info!("Deleting workout schedule {}...", schedule_id);

        let client = self.api_client().await?;
        // Retried: a retry after a delete that did reach Connect just finds it gone
        match with_retry(|| client.delete_workout_schedule(schedule_id)).await {
            Ok(()) => info!("Deleted workout schedule {}.", schedule_id),
            Err(GarminError::NotFound(_)) => {
                warn!(
                    "Workout schedule {} not found, already deleted",
                    schedule_id
                )
            }
            Err(e) => {
                return Err(log_error(
                    "Error deleting workout schedule",
                    ConnectError::DeleteWorkoutSchedule(schedule_id, e),
                ));
            }
        }

        Ok(())
    }

    /// Refreshes the token if needed and builds an API client for the domain of the account.
    async fn api_client(&self) -> Result<GarminClient> {
        if let Some(client) = self.fresh_client() {
            return Ok(client);
        }

        let _auth = self.auth.lock().await;
        // Another call may have refreshed the token while this one waited
        if let Some(client) = self.fresh_client() {
            return Ok(client);
        }
        self.refresh_token().await?;
        self.session
            .read()
            .unwrap()
            .client()
            .ok_or_else(ConnectError::LoginRequired)
    }

    /// API client for the stored token, `None` if there is none or it is about to expire.
    fn fresh_client(&self) -> Option<GarminClient> {
        let session = self.session.read().unwrap();
        // Refreshed ahead of the real expiration so the token does not run out mid-download
        session
            .oauth2
            .as_ref()
            .filter(|t| t.expires_at - TOKEN_EXPIRY_MARGIN_SECS > chrono::Utc::now().timestamp())?;
        session.client()
    }

    /// Lists every workout stored in Connect.
    pub async fn list_workouts(&self) -> Result<Vec<WorkoutSummary>> {
        info!("Listing workouts...");

        let client = self.api_client().await?;

        let workouts = Self::fetch_workouts(&client).await?;
        info!("Listed {} workouts.", workouts.len());

        Ok(workouts)
    }

    /// Creates `workout` in Connect, returning the entry assigned to it.
    pub async fn create_workout<T: Serialize>(&self, workout: &T) -> Result<WorkoutSummary> {
        info!("Creating workout...");

        let client = self.api_client().await?;

        // Not retried: a request that timed out after reaching Connect would duplicate the workout
        let created: WorkoutSummary = client
            .post_json("/workout-service/workout", workout)
            .await
            .map_err(|e| log_error("Error creating workout", ConnectError::CreateWorkout(e)))?;
        info!(
            "Created workout '{}' with id {}.",
            created.workout_name, created.workout_id
        );

        Ok(created)
    }

    /// Replaces the Connect workout `id` with `workout`, whose `workoutId` is set to `id`.
    pub async fn update_workout<T: Serialize>(&self, id: u64, workout: &T) -> Result<()> {
        info!("Updating workout {}...", id);

        let mut body = serde_json::to_value(workout)?;
        if let Some(fields) = body.as_object_mut() {
            fields.insert("workoutId".to_string(), id.into());
        }

        let client = self.api_client().await?;

        let path = format!("/workout-service/workout/{}", id);
        with_retry(|| client.put_json(&path, &body))
            .await
            .map_err(|e| log_error("Error updating workout", ConnectError::UpdateWorkout(id, e)))?;
        info!("Updated workout {}.", id);

        Ok(())
    }

    /// Queues the Connect workout `workout_id`, named `name`, for delivery to the device `unit_id`
    /// on its next sync.
    pub async fn send_workout_to_device(
        &self,
        workout_id: u64,
        name: &str,
        unit_id: u64,
    ) -> Result<()> {
        info!("Sending workout {} to device {}...", workout_id, unit_id);

        let client = self.api_client().await?;

        let message = [DeviceMessage {
            device_id: unit_id,
            message_url: format!("workout-service/workout/FIT/{}", workout_id),
            message_type: "workouts",
            message_name: name,
            group_name: None,
            priority: 1,
            file_type: "FIT",
            meta_data_id: workout_id,
        }];

        // Not retried: a request that timed out after reaching Connect would queue the workout twice
        client
            .post_json::<_, serde_json::Value>("/device-service/devicemessage/messages", &message)
            .await
            .map_err(|e| {
                log_error(
                    "Error sending workout",
                    ConnectError::SendWorkout(workout_id, unit_id, e),
                )
            })?;
        info!("Sent workout {} to device {}.", workout_id, unit_id);

        Ok(())
    }

    pub async fn list_weight(&self, from: Option<u32>) -> Result<Vec<BodyMetric>> {
        info!("Listing weight entries...");

        let client = self.api_client().await?;
        let end_date = chrono::Local::now().date_naive();

        let entries = match from {
            Some(from) => {
                let start_date = chrono::DateTime::from_timestamp(from as i64, 0)
                    .ok_or_else(|| {
                        log_error(
                            "Error parsing start timestamp",
                            ConnectError::InvalidTimestamp(from),
                        )
                    })?
                    .with_timezone(&chrono::Local)
                    .date_naive();
                Self::fetch_weight_range(&client, start_date, end_date).await?
            }
            None => {
                // No start date: walk back year by year until history runs dry
                let mut entries = Vec::new();
                let mut chunk_end = end_date;
                let mut empty_chunks = 0;
                while empty_chunks < WEIGHT_EMPTY_CHUNKS_STOP {
                    let chunk_start = chunk_end
                        .checked_sub_months(chrono::Months::new(WEIGHT_CHUNK_MONTHS))
                        .and_then(|d| d.succ_opt())
                        .unwrap_or(chrono::NaiveDate::MIN);
                    let chunk = Self::fetch_weight_range(&client, chunk_start, chunk_end).await?;
                    if chunk.is_empty() {
                        empty_chunks += 1;
                    } else {
                        empty_chunks = 0;
                        entries.extend(chunk);
                    }
                    let Some(prev) = chunk_start.pred_opt() else {
                        break;
                    };
                    chunk_end = prev;
                }
                entries
            }
        };

        let metrics: Vec<BodyMetric> = entries
            .iter()
            .filter_map(|w| BodyMetric::try_from(w).ok())
            .collect();
        info!(
            "Listed {} weight entries ({} valid).",
            entries.len(),
            metrics.len()
        );

        Ok(metrics)
    }

    async fn fetch_weight_range(
        client: &GarminClient,
        start_date: chrono::NaiveDate,
        end_date: chrono::NaiveDate,
    ) -> Result<Vec<WeightEntry>> {
        let path = format!(
            "/weight-service/weight/dateRange?startDate={}&endDate={}",
            start_date.format("%Y-%m-%d"),
            end_date.format("%Y-%m-%d")
        );
        let result: WeightRange = with_retry(|| client.get_json(&path))
            .await
            .map_err(|e| log_error("Error fetching weight", ConnectError::FetchWeight(e)))?;

        Ok(result.date_weight_list)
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

    async fn fetch_workouts(client: &GarminClient) -> Result<Vec<WorkoutSummary>> {
        let mut workouts = Vec::new();
        loop {
            let path = format!(
                "/workout-service/workouts?start={}&limit={}",
                workouts.len(),
                WORKOUT_LIST_STEP
            );
            let result: Vec<WorkoutSummary> =
                with_retry(|| client.get_json(&path)).await.map_err(|e| {
                    log_error(
                        "Error fetching workout page",
                        ConnectError::FetchWorkouts(e),
                    )
                })?;
            let page_len = result.len();
            workouts.extend(result);

            if page_len < WORKOUT_LIST_STEP as usize {
                break;
            }
        }

        Ok(workouts)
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

    fn read_keyring<T: DeserializeOwned>(key: &str) -> Result<Option<T>> {
        // Tests must never see nor touch the credentials of the real user
        if cfg!(test) {
            return Ok(None);
        }

        let entry = Self::keyring_entry(key)?;
        match entry.get_password() {
            Ok(json) => Ok(Some(serde_json::from_str(&json).map_err(|e| {
                log_error(
                    &format!("Error deserializing token '{}'", key),
                    ConnectError::Serialization(e),
                )
            })?)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(log_error(
                &format!("Error reading token '{}' from keyring", key),
                ConnectError::Keyring(e),
            )),
        }
    }

    /// Keyring calls go through D-Bus and can wait on the user unlocking it, so they run on the
    /// blocking thread pool.
    async fn write_keyring<T: Serialize>(key: &'static str, value: &T) -> Result<()> {
        if cfg!(test) {
            return Ok(());
        }

        let json = serde_json::to_string(value).map_err(|e| {
            log_error(
                &format!("Error serializing key '{}'", key),
                ConnectError::Serialization(e),
            )
        })?;
        tokio::task::spawn_blocking(move || {
            Self::keyring_entry(key)?.set_password(&json).map_err(|e| {
                log_error(
                    &format!("Error writing key '{}' to keyring", key),
                    ConnectError::Keyring(e),
                )
            })
        })
        .await
        .expect("Keyring task panicked")
    }

    async fn delete_keyring(key: &'static str) -> Result<()> {
        if cfg!(test) {
            return Ok(());
        }

        tokio::task::spawn_blocking(
            move || match Self::keyring_entry(key)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(log_error(
                    &format!("Error deleting key '{}' from keyring", key),
                    ConnectError::Keyring(e),
                )),
            },
        )
        .await
        .expect("Keyring task panicked")
    }

    fn keyring_entry(key: &str) -> Result<keyring::Entry> {
        keyring::Entry::new(&constants::APP_NAME, key).map_err(|e| {
            log_error(
                &format!("Error opening keyring entry '{}'", key),
                ConnectError::Keyring(e),
            )
        })
    }
}

/// Runs `op`, retrying it on transient errors. Those of the server are waited out with growing
/// delays; without network there is nothing to wait for, so a single quick retry is made and the
/// caller can go on without Connect.
async fn with_retry<T, F, Fut>(mut op: F) -> std::result::Result<T, GarminError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = std::result::Result<T, GarminError>>,
{
    let mut attempt = 1;
    loop {
        let err = match op().await {
            Ok(value) => return Ok(value),
            Err(e) => e,
        };
        let (attempts, delay) = match &err {
            GarminError::RateLimited => (RETRY_ATTEMPTS, RETRY_BASE_DELAY * 2_u32.pow(attempt - 1)),
            GarminError::Api { status, .. } if *status >= 500 => {
                (RETRY_ATTEMPTS, RETRY_BASE_DELAY * 2_u32.pow(attempt - 1))
            }
            GarminError::Http(e) if e.is_timeout() || e.is_connect() => {
                (NETWORK_RETRY_ATTEMPTS, NETWORK_RETRY_DELAY)
            }
            _ => return Err(err),
        };
        if attempt >= attempts {
            return Err(err);
        }
        warn!(
            "Transient Garmin error ({}), retrying in {:?} ({}/{})",
            err, delay, attempt, attempts
        );
        tokio::time::sleep(delay).await;
        attempt += 1;
    }
}

fn log_error(line: &str, err: ConnectError) -> ConnectError {
    error!("{}: {}", line, err);
    err
}
