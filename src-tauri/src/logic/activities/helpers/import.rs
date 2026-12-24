use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;

use chrono::{Local, TimeZone, offset::LocalResult};
use rayon::{iter::Either, prelude::*};
use rusqlite_orm::{database::DatabasePool, errors::DatabaseError, rusqlite::Transaction};
use tauri_plugin_log::log::{error, info, warn};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        activity::Activity, activity_pending::ActivityPending, activity_step::ActivityStep,
        device::Device, user::User,
    },
    dto::notifications::{NotificationDefinition, NotificationKind},
    dto::user::UserData,
    fit::{FitFile, parser::FitParser},
    garmin::DownloadedFiles,
    logic::{
        exercises::helpers::progressions::progression_suggestions,
        report_error, settings_language, store_pending_files,
        workouts::helpers::{plate_notes::refresh_loads, sync::spawn_workout_sync},
    },
    utils::events::{ProgressionsAvailable, UserChanged},
    utils::notifications::show_notification,
    utils::{
        constants,
        translations::{Languages, translate, translate_and_replace},
    },
};

use crate::{
    garmin::connect::ConnectActivityEdits,
    logic::activities::helpers::{
        connect_edits::{apply_connect_edits, fetch_connect_edits},
        geolocation::spawn_geolocation_update,
    },
};

/// Reads and imports the `.fit` files at `files` as activities; returns how many were imported.
pub(crate) async fn import_file_paths<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    files: Vec<PathBuf>,
) -> Result<usize, String> {
    let lang = settings_language(settings);
    // Reading the files is blocking work, done before taking a pooled connection
    let files = tokio::task::spawn_blocking(move || {
        files
            .iter()
            .filter_map(|path| match FitFile::read(path) {
                Ok(file) => Some(file),
                Err(e) => {
                    error!("Error reading activity file {}: {}", path.display(), e);
                    notify_parse_error(&path.display().to_string(), &e.to_string(), lang);
                    None
                }
            })
            .collect::<Vec<FitFile>>()
    })
    .await
    .expect("FIT reading task panicked");
    let parsed = prepare_files(pool, connect, files).await;

    let res = pool
        .run_in_transaction(async move |tx| Ok(import_file_list(tx, parsed).await?))
        .await
        .map_err(|e| e.to_string());

    finish_activity_import(pool, settings, connect, mtp, app, res)
}

/// Imports as activities of `device` the `.fit` files fetched from it. Those that fail to parse, or
/// all of them if the transaction is rolled back, are stored as pending. With `sync_mark`, the
/// device's last activity sync is moved to it in the same transaction. The outcome is left for
/// `finish_activity_import`.
pub(crate) async fn import_pending_activities(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    downloaded: DownloadedFiles,
    device: &mut Device,
    sync_mark: Option<u32>,
) -> Result<ImportedFiles, DatabaseError> {
    let DownloadedFiles {
        files,
        failed: not_downloaded,
    } = downloaded;
    // Prepared before taking a pooled connection. The files are kept to store them as pending if
    // the transaction fails; their clones share the contents
    let parsed = prepare_files(pool, connect, files.clone()).await;
    let mut tx_device = device.clone();
    let res = pool
        .run_in_transaction(async move |tx| {
            let mut imported = import_device_files(tx, parsed, &mut tx_device, sync_mark).await?;
            ActivityPending::replace(tx, &tx_device.serial, &not_downloaded).await?;
            imported.not_downloaded = not_downloaded.len();
            Ok((imported, tx_device))
        })
        .await;

    let pending_dir = &constants::PENDING_DOWNLOAD_ACTIVITIES_FOLDER;
    match res {
        Ok((imported, updated_device)) => {
            *device = updated_device;
            store_pending_files(
                pending_dir,
                &device.serial,
                &imported
                    .failed
                    .iter()
                    .map(|(file, _)| file)
                    .collect::<Vec<_>>(),
            )
            .await;
            Ok(imported)
        }
        Err(e) => {
            store_pending_files(
                pending_dir,
                &device.serial,
                &files.iter().collect::<Vec<_>>(),
            )
            .await;
            Err(e)
        }
    }
}

/// Ends an import of activities: notifies how it went, syncs in the background the workouts whose
/// loads changed and looks up the place names of the imported activities, then returns how many
/// there are. On failure, notifies the error.
pub(crate) fn finish_activity_import<E: std::fmt::Display, R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    res: Result<ImportedFiles, E>,
) -> Result<usize, String> {
    match res {
        Ok(imported) => {
            notify_import(app, &imported, settings_language(settings));
            if !imported.user_data.is_empty() {
                let _ = UserChanged.emit(app);
            }
            spawn_workout_sync(
                pool,
                settings,
                connect,
                mtp,
                imported.refreshed_workouts,
                true,
            );
            if !imported.activities.is_empty() {
                spawn_geolocation_update(pool, connect, app);
            }
            Ok(imported.activities.len())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_import_activities",
            "Error importing activities",
        )),
    }
}

/// Tells the user, once the import is committed, how it went: files that failed to download or parse,
/// activities imported, new records and progressions. Also lets the frontend know whether any
/// progression is pending.
fn notify_import<R: Runtime>(app: &AppHandle<R>, imported: &ImportedFiles, lang: Languages) {
    for (file, e) in &imported.failed {
        notify_parse_error(&file.name, e, lang);
    }
    if imported.not_downloaded > 0 {
        show_notification(NotificationDefinition {
            title: translate("error_import_activities", lang),
            body: translate_and_replace(
                "n_activities_not_downloaded",
                &[&imported.not_downloaded.to_string()],
                lang,
            ),
            kind: NotificationKind::Persistant,
        });
    }

    if !imported.activities.is_empty() {
        show_notification(NotificationDefinition {
            title: translate("ok_import_activities", lang),
            body: translate_and_replace(
                "imported_n_activities",
                &[&imported.activities.len().to_string()],
                lang,
            ),
            kind: NotificationKind::Temporal,
        });
    }
    if imported.new_prs {
        notify_new_prs(lang);
    }
    if imported.imported_progression {
        notify_progression_available(lang);
    }

    if let Some(any_progression) = imported.any_progression {
        let _ = ProgressionsAvailable(any_progression).emit(app);
    }
}

/// Congratulates the user on a new personal record.
pub(in crate::logic::activities) fn notify_new_prs(lang: Languages) {
    show_notification(NotificationDefinition {
        title: translate("new_record", lang),
        body: translate("contratulations_pr", lang),
        kind: NotificationKind::Temporal,
    });
}

/// Tells the user some exercise is ready to progress.
pub(in crate::logic::activities) fn notify_progression_available(lang: Languages) {
    show_notification(NotificationDefinition {
        title: translate("progression_available", lang),
        body: translate("progression_available_msg", lang),
        kind: NotificationKind::Temporal,
    });
}

/// Shows the notification of an activity file that could not be read or parsed.
fn notify_parse_error(name: &str, error: &str, lang: Languages) {
    let title = Path::new(name)
        .file_name()
        .map_or_else(|| name.to_string(), |n| n.to_string_lossy().into_owned());
    show_notification(NotificationDefinition {
        title,
        body: translate_and_replace("error_parsing_activity", &[error], lang),
        kind: NotificationKind::Persistant,
    });
}

/// Outcome of `import_file_list`.
#[derive(Default)]
pub(crate) struct ImportedFiles {
    /// Dates of the activities inserted.
    pub activities: Vec<u32>,
    /// Files that could not be parsed, with the parse error.
    pub failed: Vec<(FitFile, String)>,
    /// Activities that could not be downloaded, left pending for the next import.
    pub not_downloaded: usize,
    /// Whether any of the inserted activities holds a new personal record.
    pub new_prs: bool,
    /// Whether some exercise of the inserted activities has a progression suggestion pending.
    pub imported_progression: bool,
    /// Whether any exercise has a progression suggestion pending, checked only when activities
    /// were inserted (otherwise it cannot have changed).
    pub any_progression: Option<bool>,
    /// Workouts whose percentage loads changed with the inserted sets.
    pub refreshed_workouts: Vec<u16>,
    /// Start of the latest inserted activity of each registered device that recorded one.
    pub latest_by_device: HashMap<String, u32>,
    /// What the inserted activities filled of the profile, as the user hadn't set it.
    pub user_data: UserData,
    /// Inserted activities not linked to Connect, with the file each was parsed from.
    pub unlinked: Vec<(u32, FitFile)>,
}

/// Outcome of `parse_files`.
#[derive(Default)]
pub(crate) struct ParsedFiles {
    /// Activities parsed, oldest first.
    pub activities: Vec<Activity>,
    /// Files that could not be parsed, with the parse error.
    pub failed: Vec<(FitFile, String)>,
    /// What the user edited on Connect of the activities, by start, applied as they are inserted.
    pub connect_edits: HashMap<u32, ConnectActivityEdits>,
    /// File each activity was parsed from, by start.
    pub sources: HashMap<u32, FitFile>,
}

/// Parses `files` off the async runtime and completes them with Connect, linking each activity to
/// its Connect one and fetching the edits made there, unless it is already stored. Every import goes
/// through here, before taking the pooled connection that stores it, so the requests never hold the
/// database.
pub(crate) async fn prepare_files(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    files: Vec<FitFile>,
) -> ParsedFiles {
    let mut parsed = tokio::task::spawn_blocking(move || parse_files(&files))
        .await
        .expect("FIT parsing task panicked");
    fetch_connect_edits(pool, connect, &mut parsed).await;
    parsed
}

/// Parses a batch of `.FIT` files in parallel. Blocking work, to run outside the async runtime and
/// before opening the transaction that imports them.
pub(crate) fn parse_files(files: &[FitFile]) -> ParsedFiles {
    let (parsed, failed): (Vec<_>, Vec<_>) = files.par_iter().partition_map(|file| {
        info!("Parsing activity file {}", file.name);
        match Activity::try_from(FitParser::from_fit_file(file.clone())) {
            Ok(mut activity) => {
                // Known up front when downloaded from Connect, saving the later lookup
                if let Some(id) = file.activity_id {
                    activity.connect_id = Some(id.to_string());
                }
                Either::Left((activity, file.clone()))
            }
            Err(e) => {
                error!("Error parsing activity file {}: {}", file.name, e);
                Either::Right((file.clone(), e.to_string()))
            }
        }
    });

    let sources = parsed
        .iter()
        .map(|(activity, file)| (activity.date, file.clone()))
        .collect();
    let mut activities: Vec<Activity> = parsed.into_iter().map(|(activity, _)| activity).collect();
    activities.sort_by_key(|s| s.date);

    ParsedFiles {
        activities,
        failed,
        connect_edits: HashMap::new(),
        sources,
    }
}

/// Inserts each new activity parsed (plus its exercises/series/heart rate/GPS/speeds) in the given
/// transaction, then refreshes personal records.
pub(crate) async fn import_file_list(
    tx: &Transaction<'_>,
    parsed: ParsedFiles,
) -> Result<ImportedFiles, DatabaseError> {
    let ParsedFiles {
        mut activities,
        failed,
        connect_edits,
        mut sources,
    } = parsed;
    let mut success = Vec::new();
    let mut unlinked = Vec::new();
    let mut handled_exercises: HashSet<(u16, u16)> = HashSet::new();

    let dates: Vec<u32> = activities.iter().map(|s| s.date).collect();
    let mut existing_activities = Activity::get_existing_dates(tx, &dates).await?;
    let known_devices = if activities.is_empty() {
        HashSet::new()
    } else {
        Device::get_serials(tx).await?
    };
    let mut handled_workouts = HashMap::new();
    let mut latest_by_device: HashMap<String, u32> = HashMap::new();
    // From the latest activity that tells each
    let mut user_data = UserData::default();

    // Newest first, as `insert_full` stores each workout only with its latest activity
    for activity in activities.iter_mut().rev() {
        let formatted_time = match Local.timestamp_opt(activity.date as i64, 0) {
            LocalResult::Single(date) => date.format("%H:%M:%S %d/%m/%Y").to_string(),
            _ => String::new(),
        };
        info!(
            "Importing activity {} - {}...",
            activity.name, formatted_time
        );
        if existing_activities.contains(&activity.date) {
            warn!("Activity with date {} already exists", activity.date);
            continue;
        }

        // Before anything is computed from its sets: records, progressions and percentage loads
        if let Some(edits) = connect_edits.get(&activity.date) {
            apply_connect_edits(tx, activity, edits).await?;
        }

        // The serial recorded in the file may belong to a device that isn't registered
        activity.device = activity.device.take().filter(|s| known_devices.contains(s));
        Activity::insert_full(tx, activity, &mut handled_workouts).await?;

        handled_exercises.extend(
            activity
                .steps
                .iter()
                .filter_map(|serie| serie.ex_cat.zip(serie.ex_id)),
        );
        if let Some(serial) = &activity.device {
            let latest = latest_by_device.entry(serial.clone()).or_default();
            *latest = (*latest).max(activity.date);
        }
        user_data.gender = user_data.gender.or(activity.user_data.gender);
        user_data.height = user_data.height.or(activity.user_data.height);
        if activity.connect_id.is_none()
            && let Some(file) = sources.remove(&activity.date)
        {
            unlinked.push((activity.date, file));
        }
        existing_activities.insert(activity.date);
        success.push(activity.date);
    }
    // Back to chronological order
    success.reverse();
    unlinked.reverse();

    let user_data = if user_data.is_empty() {
        UserData::default()
    } else {
        User::fill(tx, &user_data).await?
    };

    let (new_prs, imported_progression, any_progression, refreshed_workouts) = if success.is_empty()
    {
        (false, false, None, Vec::new())
    } else {
        let stats = refresh_stats(tx, &handled_exercises, &success).await?;
        (
            stats.new_prs,
            stats.progression,
            Some(stats.any_progression),
            stats.refreshed_workouts,
        )
    };

    Ok(ImportedFiles {
        activities: success,
        failed,
        not_downloaded: 0,
        new_prs,
        imported_progression,
        any_progression,
        refreshed_workouts,
        latest_by_device,
        user_data,
        unlinked,
    })
}

/// Outcome of `refresh_stats`.
pub(in crate::logic::activities) struct RefreshedStats {
    /// Whether any of the new activities holds a new personal record.
    pub new_prs: bool,
    /// Whether some of their exercises has a progression suggestion pending.
    pub progression: bool,
    /// Whether any exercise has a progression suggestion pending.
    pub any_progression: bool,
    /// Workouts whose percentage loads changed with the new sets.
    pub refreshed_workouts: Vec<u16>,
}

/// Recomputes what derives from the sets of `exercises` once the `activities` with them are stored:
/// records, intensities, performances, percentage loads and progression suggestions.
pub(in crate::logic::activities) async fn refresh_stats(
    tx: &Transaction<'_>,
    exercises: &HashSet<(u16, u16)>,
    activities: &[u32],
) -> Result<RefreshedStats, DatabaseError> {
    let new_prs = ActivityStep::update_prs(tx, exercises, activities).await?;
    ActivityStep::update_percentages(tx, exercises).await?;
    let refreshed_workouts = refresh_loads(tx, Some(exercises)).await?;

    // Evaluated once: tells both whether the exercises progress and whether any does
    let suggested = progression_suggestions(tx).await?;
    Ok(RefreshedStats {
        new_prs,
        progression: exercises.iter().any(|e| suggested.contains_key(e)),
        any_progression: !suggested.is_empty(),
        refreshed_workouts,
    })
}

/// Imports the activities parsed from the `.fit` files fetched from `device` and, with `sync_mark`,
/// moves its last activity sync to it. The devices that recorded the imported activities, like the
/// watches behind a Connect import, move their own mark up to their latest activity: just that far,
/// as whatever they recorded later may not have been uploaded yet.
pub(crate) async fn import_device_files(
    tx: &mut Transaction<'_>,
    parsed: ParsedFiles,
    device: &mut Device,
    sync_mark: Option<u32>,
) -> Result<ImportedFiles, DatabaseError> {
    let fetched = parsed.activities.len() + parsed.failed.len();
    let res = if fetched > 0 {
        info!("Fetched {} activity files", fetched);
        import_file_list(tx, parsed).await?
    } else {
        ImportedFiles::default()
    };

    for (serial, latest) in &res.latest_by_device {
        if *serial != device.serial {
            Device::advance_activity_sync(tx, serial, *latest).await?;
        }
    }

    if let Some(mark) = sync_mark {
        device.last_activity_sync = Some(mark);
        // Only the mark: the rest of `device` was read before the download and may be outdated
        Device::set_activity_sync(tx, &device.serial, mark).await?;
    }

    Ok(res)
}
