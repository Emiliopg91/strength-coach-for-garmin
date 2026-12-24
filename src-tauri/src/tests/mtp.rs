//! The USB transfers against mtp-rs virtual devices: MTP storages backed by a temporary folder,
//! laid out like a Garmin watch.

use std::{
    path::{Path, PathBuf},
    sync::{
        RwLock,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use mtp_rs::virtual_device::{
    VirtualDeviceConfig, VirtualStorageConfig, register_virtual_device, unregister_virtual_device,
};
use rusqlite_orm::{dao::Repository, database::DatabasePool};
use rustyfit::profile::typedef::Intensity;
use tauri::{AppHandle, test::MockRuntime};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        activities::pending::ActivityPending,
        devices::{Device, DeviceRepository},
        user::WeightUnit,
        workouts::{
            Workout,
            device::{DeviceStatus, WorkoutDeviceRepository},
            planning::WorkoutPlanning,
            step::WorkoutStep,
        },
    },
    dto::app::Settings,
    fit::{FitFile, parser::FitParser, writer::FitWriter},
    garmin::{DownloadedFiles, connect::ConnectClient, mtp::MtpClient},
    logic::{
        activities::helpers::import::import_pending_activities,
        garmin,
        prompts::helpers::requests::{AppPrompter, Prompts},
        workouts,
    },
    tests::common,
    utils::{constants, translations::Languages, weight::from_kg},
};

/// A virtual watch, unregistered and its folder removed when dropped. Its serial is unique in the
/// run, as the registry of virtual devices is shared by the tests running in parallel.
struct VirtualWatch {
    serial: String,
    location_id: u64,
    dir: PathBuf,
}

impl VirtualWatch {
    /// A watch with the folders `GARMIN/Activity`, `GARMIN/Workouts` and `GARMIN/NewFiles`, reported
    /// as made by `manufacturer`.
    fn new(manufacturer: &str) -> Self {
        let dir = Self::create_dir();
        for folder in [
            constants::MTP_GARMIN_ACTIVITY_FOLDER,
            constants::MTP_GARMIN_WORKOUTS_FOLDER,
            constants::MTP_GARMIN_NEW_FILES_FOLDER,
        ] {
            std::fs::create_dir_all(dir.join(constants::MTP_GARMIN_ROOT_FOLDER).join(folder))
                .unwrap();
        }
        Self::register(manufacturer, dir)
    }

    /// A watch whose storage has no `GARMIN` folder.
    fn empty() -> Self {
        Self::register("Garmin", Self::create_dir())
    }

    fn create_dir() -> PathBuf {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "gtrs-test-mtp-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn register(manufacturer: &str, dir: PathBuf) -> Self {
        let serial = format!("virtual-{}", dir.file_name().unwrap().to_string_lossy());
        let info = register_virtual_device(&VirtualDeviceConfig {
            manufacturer: manufacturer.to_string(),
            model: "Virtual Watch".to_string(),
            serial: serial.clone(),
            storages: vec![VirtualStorageConfig {
                description: "Internal Storage".to_string(),
                capacity: 64 * 1024 * 1024,
                backing_dir: dir.clone(),
                read_only: false,
            }],
            event_poll_interval: Duration::ZERO,
            watch_backing_dirs: false,
            ..Default::default()
        });
        Self {
            serial,
            location_id: info.location_id,
            dir,
        }
    }

    fn folder(&self, folder: &str) -> PathBuf {
        self.dir
            .join(constants::MTP_GARMIN_ROOT_FOLDER)
            .join(folder)
    }

    /// Writes `data` as `GARMIN/<folder>/<name>`.
    fn put(&self, folder: &str, name: &str, data: &[u8]) {
        std::fs::write(self.folder(folder).join(name), data).unwrap();
    }

    /// Names of the files in `GARMIN/<folder>`, sorted.
    fn files(&self, folder: &str) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.folder(folder))
            .unwrap()
            .map(|e| e.unwrap())
            .filter(|e| e.file_type().unwrap().is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn read(&self, folder: &str, name: &str) -> Vec<u8> {
        std::fs::read(self.folder(folder).join(name)).unwrap()
    }
}

impl Drop for VirtualWatch {
    fn drop(&mut self) {
        unregister_virtual_device(self.location_id);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("src/tests/fixtures/{name}.fit")),
    )
    .unwrap()
}

fn names(files: &[FitFile]) -> Vec<String> {
    let mut names: Vec<String> = files.iter().map(|f| f.name.clone()).collect();
    names.sort();
    names
}

fn mtp() -> MtpLock {
    MtpLock::new(tokio::sync::Mutex::new(MtpClient::default()))
}

// Transfers

#[tokio::test]
async fn activities_newer_than_the_date_are_downloaded_and_other_files_skipped() {
    let watch = VirtualWatch::new("Garmin");
    let activity = constants::MTP_GARMIN_ACTIVITY_FOLDER;
    watch.put(activity, "2026-01-01-08-00-00.fit", &fixture("strength_1"));
    watch.put(activity, "2026-02-01-08-00-00.FIT", &fixture("strength_2"));
    watch.put(activity, "2026-03-01-08-00-00.fit", &fixture("strength_3"));
    watch.put(activity, "2026-04-01-08-00-00.txt", b"not a FIT file");
    std::fs::create_dir(watch.folder(activity).join("2026-05-01-08-00-00.fit")).unwrap();

    let files = MtpClient::default()
        .download_activities_since(&watch.serial, "2026-01-15-00-00-00".to_string(), &[])
        .await
        .unwrap()
        .files;

    assert_eq!(
        names(&files),
        ["2026-02-01-08-00-00.FIT", "2026-03-01-08-00-00.fit"]
    );
    let third = files
        .iter()
        .find(|f| f.name.starts_with("2026-03"))
        .unwrap();
    assert_eq!(third.data[..], fixture("strength_3")[..]);
}

#[tokio::test]
async fn workouts_are_downloaded_from_their_folder() {
    let watch = VirtualWatch::new("Garmin");
    watch.put(
        constants::MTP_GARMIN_WORKOUTS_FOLDER,
        "Push_workout.fit",
        b"push",
    );
    watch.put(constants::MTP_GARMIN_WORKOUTS_FOLDER, "readme.txt", b"text");
    watch.put(
        constants::MTP_GARMIN_NEW_FILES_FOLDER,
        "Pull_workout.fit",
        b"pull",
    );

    let files = MtpClient::default()
        .download_workouts(&watch.serial)
        .await
        .unwrap();

    assert_eq!(names(&files), ["Push_workout.fit"]);
    assert_eq!(files[0].data[..], b"push"[..]);
}

#[tokio::test]
async fn uploads_replace_files_of_the_same_name() {
    let watch = VirtualWatch::new("Garmin");
    let new_files = constants::MTP_GARMIN_NEW_FILES_FOLDER;
    watch.put(new_files, "Push_workout.fit", b"old");
    watch.put(new_files, "Other.fit", b"other");

    let outcomes = MtpClient::default()
        .upload_files(
            &watch.serial,
            new_files,
            vec![
                ("Push_workout.fit".to_string(), b"new".to_vec()),
                ("Pull_workout.fit".to_string(), b"pull".to_vec()),
            ],
        )
        .await
        .unwrap();

    assert!(outcomes.iter().all(Result::is_ok));
    assert_eq!(
        watch.files(new_files),
        ["Other.fit", "Pull_workout.fit", "Push_workout.fit"]
    );
    assert_eq!(watch.read(new_files, "Push_workout.fit"), b"new");
    assert_eq!(watch.read(new_files, "Pull_workout.fit"), b"pull");
}

#[tokio::test]
async fn schedule_is_uploaded_and_reads_back() {
    let watch = VirtualWatch::new("Garmin");
    let plans: Vec<WorkoutPlanning> = Vec::new();
    let data = FitWriter::from(&plans)
        .into_bytes(Languages::English, WeightUnit::Kilograms)
        .unwrap();

    MtpClient::default()
        .upload_file(
            &watch.serial,
            constants::MTP_GARMIN_NEW_FILES_FOLDER,
            constants::MTP_GARMIN_SCHEDULE_FILE,
            data.clone(),
        )
        .await
        .unwrap();

    assert_eq!(
        watch.read(
            constants::MTP_GARMIN_NEW_FILES_FOLDER,
            constants::MTP_GARMIN_SCHEDULE_FILE
        ),
        data
    );
}

#[tokio::test]
async fn workouts_are_deleted_from_either_folder_whatever_the_case() {
    let watch = VirtualWatch::new("Garmin");
    watch.put(
        constants::MTP_GARMIN_WORKOUTS_FOLDER,
        "Push_workout.fit",
        b"push",
    );
    watch.put(
        constants::MTP_GARMIN_WORKOUTS_FOLDER,
        "Legs_workout.fit",
        b"legs",
    );
    watch.put(
        constants::MTP_GARMIN_NEW_FILES_FOLDER,
        "Pull_workout.fit",
        b"pull",
    );

    let outcomes = MtpClient::default()
        .delete_workouts(
            &watch.serial,
            &[
                "push_WORKOUT.fit".to_string(),
                "Pull_workout.fit".to_string(),
                "Missing_workout.fit".to_string(),
            ],
        )
        .await
        .unwrap();

    let outcomes: Vec<bool> = outcomes.into_iter().map(Result::unwrap).collect();
    assert_eq!(outcomes, [true, true, false]);
    assert_eq!(
        watch.files(constants::MTP_GARMIN_WORKOUTS_FOLDER),
        ["Legs_workout.fit"]
    );
    assert!(
        watch
            .files(constants::MTP_GARMIN_NEW_FILES_FOLDER)
            .is_empty()
    );
}

#[tokio::test]
async fn a_storage_without_the_garmin_folder_fails() {
    let watch = VirtualWatch::empty();

    assert!(
        MtpClient::default()
            .download_workouts(&watch.serial)
            .await
            .is_err()
    );
    assert!(
        MtpClient::default()
            .upload_file(
                &watch.serial,
                constants::MTP_GARMIN_NEW_FILES_FOLDER,
                "Push_workout.fit",
                b"push".to_vec(),
            )
            .await
            .is_err()
    );
}

#[tokio::test]
async fn an_unplugged_device_fails() {
    let serial = {
        let watch = VirtualWatch::new("Garmin");
        watch.serial.clone()
    };

    assert!(
        MtpClient::default()
            .download_workouts(&serial)
            .await
            .is_err()
    );
}

/// Every operation of a held device shares a session, which has to keep up with what the previous
/// ones changed.
#[tokio::test]
async fn a_held_device_runs_every_operation_until_released() {
    let watch = VirtualWatch::new("Garmin");
    let new_files = constants::MTP_GARMIN_NEW_FILES_FOLDER;
    let name = "Push_workout.fit".to_string();
    watch.put(constants::MTP_GARMIN_WORKOUTS_FOLDER, &name, b"old");

    let mut client = MtpClient::default();
    client.hold(&watch.serial).await;
    for data in [b"first".to_vec(), b"second".to_vec()] {
        client
            .upload_file(&watch.serial, new_files, &name, data.clone())
            .await
            .unwrap();
        assert_eq!(watch.files(new_files), [name.as_str()]);
        assert_eq!(watch.read(new_files, &name), data);
    }

    // From `Workouts`, then from `NewFiles`, then nowhere
    for deleted in [true, true, false] {
        let outcomes = client
            .delete_workouts(&watch.serial, std::slice::from_ref(&name))
            .await
            .unwrap();
        assert_eq!(*outcomes[0].as_ref().unwrap(), deleted);
    }
    assert!(watch.files(new_files).is_empty());
    assert!(
        client
            .download_workouts(&watch.serial)
            .await
            .unwrap()
            .is_empty()
    );

    // Listed again once released
    client.release().await;
    watch.put(constants::MTP_GARMIN_WORKOUTS_FOLDER, &name, b"new");
    let files = client.download_workouts(&watch.serial).await.unwrap();
    assert_eq!(names(&files), [name]);
}

#[tokio::test]
async fn a_held_device_is_opened_again_after_a_failure() {
    let watch = VirtualWatch::new("Garmin");
    let mut client = MtpClient::default();
    client.hold(&watch.serial).await;

    assert!(
        client
            .upload_file(&watch.serial, "Missing", "a.fit", b"a".to_vec())
            .await
            .is_err()
    );
    watch.put(
        constants::MTP_GARMIN_WORKOUTS_FOLDER,
        "Push_workout.fit",
        b"push",
    );
    let files = client.download_workouts(&watch.serial).await.unwrap();
    assert_eq!(names(&files), ["Push_workout.fit"]);
    client.release().await;
}

// Devices

#[tokio::test]
async fn plugged_garmin_devices_are_listed_and_others_skipped() {
    let garmin = VirtualWatch::new("Garmin");
    let other = VirtualWatch::new("Other");
    let client = MtpClient::default();

    let listed = client.connected_serials().unwrap();
    assert!(listed.contains(&garmin.serial));
    assert!(!listed.contains(&other.serial));

    assert!(client.is_device_connected(&garmin.serial).await.unwrap());
    let serial = garmin.serial.clone();
    drop(garmin);
    assert!(!client.is_device_connected(&serial).await.unwrap());
}

/// The app state over an in-memory database with the device `serial` registered.
struct App {
    pool: DatabasePool,
    settings: SettingsLock,
    connect: ConnectHandle,
    mtp: MtpLock,
    handle: AppHandle<MockRuntime>,
}

async fn app(serial: &str) -> App {
    let pool = common::test_db().await;
    let mut device = Device {
        serial: serial.to_string(),
        model: "Virtual Watch".to_string(),
        name: "Virtual Watch".to_string(),
        last_activity_sync: None,
        last_body_composition_sync: None,
        usb: true,
        connect: false,
        strength_workout: true,
    };
    pool.run_in_transaction(async move |tx| {
        DeviceRepository::insert()
            .item(&mut device)
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();

    let settings = SettingsLock::new(RwLock::new(Settings::load(&pool).await));
    let handle = common::mock_handle();
    let prompter = AppPrompter::new(Prompts::default(), handle.clone());
    App {
        pool,
        settings,
        connect: ConnectHandle::new(ConnectClient::new(|_| {}, prompter)),
        mtp: mtp(),
        handle,
    }
}

#[tokio::test]
async fn activities_are_imported_from_the_device_once() {
    let watch = VirtualWatch::new("Garmin");
    let app = app(&watch.serial).await;
    for (i, name) in ["strength_1", "strength_2", "strength_3"]
        .iter()
        .enumerate()
    {
        watch.put(
            constants::MTP_GARMIN_ACTIVITY_FOLDER,
            &format!("2026-0{}-01-08-00-00.fit", i + 1),
            &fixture(name),
        );
    }

    let import = async || {
        garmin::import_from_device(
            &app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            &app.handle,
            &watch.serial,
        )
        .await
        .unwrap()
    };

    assert_eq!(import().await, 3);
    // The files are older than the last sync now
    assert_eq!(import().await, 0);
}

#[tokio::test]
async fn an_unreadable_device_fails_the_import_and_keeps_its_last_sync() {
    let watch = VirtualWatch::empty();
    let app = app(&watch.serial).await;

    let res = garmin::import_from_device(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        &app.handle,
        &watch.serial,
    )
    .await;

    assert!(res.is_err());
    let device = DeviceRepository::select_by_id(&app.pool, watch.serial.as_str())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(device.last_activity_sync, None);
}

/// Keeps a file from being read until dropped: without permissions, or on Windows, which has none
/// that forbid it to its owner, open for the exclusive use of this.
struct Unreadable {
    #[cfg(unix)]
    path: PathBuf,
    #[cfg(windows)]
    _file: std::fs::File,
}

#[cfg(unix)]
impl Unreadable {
    fn new(path: PathBuf) -> Self {
        Self::set_mode(&path, 0o000);
        Self { path }
    }

    fn set_mode(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;

        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }
}

#[cfg(unix)]
impl Drop for Unreadable {
    fn drop(&mut self) {
        Self::set_mode(&self.path, 0o644);
    }
}

#[cfg(windows)]
impl Unreadable {
    fn new(path: PathBuf) -> Self {
        use std::os::windows::fs::OpenOptionsExt;

        let file = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .unwrap();
        Self { _file: file }
    }
}

#[tokio::test]
async fn activities_that_fail_to_download_are_asked_for_again() {
    let watch = VirtualWatch::new("Garmin");
    let app = app(&watch.serial).await;
    let activity = constants::MTP_GARMIN_ACTIVITY_FOLDER;
    let broken = "2026-01-01-08-00-00.fit";
    watch.put(activity, broken, &fixture("strength_1"));
    watch.put(activity, "2026-02-01-08-00-00.fit", &fixture("strength_2"));

    let import = async || {
        garmin::import_from_device(
            &app.pool,
            &app.settings,
            &app.connect,
            &app.mtp,
            &app.handle,
            &watch.serial,
        )
        .await
        .unwrap()
    };

    let pending = async || {
        let serial = watch.serial.clone();
        app.pool
            .run_in_connection(async move |conn| Ok(ActivityPending::get(conn, &serial).await?))
            .await
            .unwrap()
    };

    let unreadable = Unreadable::new(watch.folder(activity).join(broken));
    assert_eq!(import().await, 1);
    assert_eq!(pending().await, [broken]);
    // Still unreadable: kept for the next import
    assert_eq!(import().await, 0);
    assert_eq!(pending().await, [broken]);

    // Older than the last sync, but pending
    drop(unreadable);
    assert_eq!(import().await, 1);
    assert!(pending().await.is_empty());
}

#[tokio::test]
async fn pending_downloads_are_kept_by_origin() {
    let app = app("watch").await;
    let mut connect = DeviceRepository::select_by_id(&app.pool, constants::CONNECT_DEVICE_SERIAL)
        .await
        .unwrap()
        .unwrap();
    let pending = async |serial: &'static str| {
        app.pool
            .run_in_connection(async move |conn| Ok(ActivityPending::get(conn, serial).await?))
            .await
            .unwrap()
    };
    app.pool
        .run_in_transaction(async |tx| {
            Ok(ActivityPending::replace(tx, "watch", &["a.fit".to_string()]).await?)
        })
        .await
        .unwrap();

    let failed = vec!["1".to_string(), "2".to_string()];
    for failed in [failed, Vec::new()] {
        let downloaded = DownloadedFiles {
            files: Vec::new(),
            failed: failed.clone(),
        };
        let imported =
            import_pending_activities(&app.pool, &app.connect, downloaded, &mut connect, None)
                .await
                .unwrap();
        assert_eq!(imported.not_downloaded, failed.len());
        assert_eq!(pending(constants::CONNECT_DEVICE_SERIAL).await, failed);
        assert_eq!(pending("watch").await, ["a.fit"]);
    }
}

#[tokio::test]
async fn workout_sent_to_a_plugged_device_lands_in_new_files() {
    let watch = VirtualWatch::new("Garmin");
    let app = app(&watch.serial).await;
    workouts::save_workout(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        false,
        Workout {
            id: 0,
            name: "Push Day".to_string(),
            enabled: true,
            notes: None,
            connect_id: None,
            connect_created_time: None,
            steps: vec![WorkoutStep::active(
                0,
                0,
                Intensity::ACTIVE,
                Some((0, 1)),
                from_kg(60.0),
                Some(10),
                None,
                None,
            )],
            progression: true,
            auto_notes: true,
            deleted: false,
        },
    )
    .await
    .unwrap();
    let id = common::workout_id_in(&app.pool, "Push Day").await;

    garmin::send_to_device(&app.pool, &app.settings, &app.mtp, id, &watch.serial)
        .await
        .unwrap();

    let new_files = constants::MTP_GARMIN_NEW_FILES_FOLDER;
    assert_eq!(watch.files(new_files), ["Push_Day_workout.fit"]);
    let sent = Workout::try_from(FitParser::from_fit_file(FitFile::new(
        "Push_Day_workout.fit",
        watch.read(new_files, "Push_Day_workout.fit"),
    )))
    .unwrap();
    assert_eq!(sent.name, "Push Day");
    assert_eq!(sent.steps.len(), 1);

    let entries = WorkoutDeviceRepository::select()
        .fetch(&app.pool)
        .await
        .unwrap();
    let entry = entries
        .iter()
        .find(|e| e.workout == id && e.device == watch.serial)
        .unwrap();
    assert_eq!(entry.status, DeviceStatus::Ok);
}
