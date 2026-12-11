use std::{fs, path::PathBuf, sync::LazyLock};

use semver::Version;
use tauri_plugin_log::{
    RotationStrategy,
    log::{info, warn},
};

#[cfg(not(debug_assertions))]
use crate::utils::appimage::APPDIR;
use crate::utils::translations::Languages;

// App block
pub static APP_TITLE: &str = "Strength Coach for Garmin";
pub static APP_NAME: LazyLock<String> = LazyLock::new(|| env!("CARGO_PKG_NAME").to_string());
pub static APP_VERSION: LazyLock<String> = LazyLock::new(|| env!("CARGO_PKG_VERSION").to_string());
pub static APP_SEM_VERSION: LazyLock<Version> =
    LazyLock::new(|| Version::parse(&APP_VERSION).unwrap());
pub static LIB_NAME: LazyLock<String> =
    LazyLock::new(|| format!("{}_lib", APP_NAME.replace('-', "_")));
pub static PID: LazyLock<u32> = LazyLock::new(std::process::id);
pub static LOCK_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    let run_dir = std::env::var("XDG_RUNTIME_DIR").expect("Could not get runtime dir");
    PathBuf::from(run_dir).join(format!("{}.lock", *APP_NAME))
});
pub static URL: &str =
    "https://api.github.com/repos/Emiliopg91/strength-coach-for-garmin/releases/latest";

pub static RULE_FILE: &str = "/etc/udev/rules.d/99-strength-coach-for-garmin.rules";
/// Rules files written by releases prior to each rename, removed when the new one is written.
pub static LEGACY_RULE_FILES: [&str; 2] = [
    "/etc/udev/rules.d/99-strength-tracker-rs.rules",
    "/etc/udev/rules.d/99-garmin-tracker-rs.rules",
];

/// Serial of the pseudo-device standing for the Garmin Connect account, seeded by the schema.
/// Its `workout_device` rows track whether each workout still has to be uploaded to Connect.
pub static CONNECT_DEVICE_SERIAL: &str = "connect";

// MTP block
pub static MTP_GARMIN_MANUFACTURER: &str = "GARMIN";
pub const MTP_GARMIN_VENDOR_ID: u16 = 0x091e;
pub static MTP_GARMIN_ROOT_FOLDER: &str = "GARMIN";
pub static MTP_GARMIN_ACTIVITY_FOLDER: &str = "Activity";
pub static MTP_GARMIN_WORKOUTS_FOLDER: &str = "Workouts";
pub static MTP_GARMIN_NEW_FILES_FOLDER: &str = "NewFiles";
pub static MTP_GARMIN_SCHEDULE_FILE: &str = "Schedule.fit";
/// Days ahead, today included, whose planned workouts are sent to the devices
pub const SCHEDULE_DAYS: i64 = 30;

// Languages block
pub static DEFAULT_LANGUAGE: Languages = Languages::English;
pub static SYSTEM_LANGUAGE: LazyLock<Languages> = LazyLock::new(|| {
    let mut lang_var = std::env::var("LANG").unwrap_or_else(|_| "C".to_string());
    lang_var = lang_var.to_lowercase();
    if lang_var == "c" {
        lang_var = Languages::English.to_string();
    }
    if lang_var.contains('_') {
        lang_var = lang_var.split('_').next().unwrap().into();
    }
    if lang_var.contains('.') {
        lang_var = lang_var.split('.').next().unwrap().into();
    }

    Languages::from(&lang_var)
});

// Dir block
pub static HOME_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| PathBuf::from(std::env::var("HOME").expect("Could not get home folder")));
pub static DATA_LOCAL_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let share_dir = HOME_DIR.join(".local").join("share");
    let dir = share_dir.join(APP_NAME.as_str());
    for legacy in LEGACY_APP_NAMES {
        migrate_legacy_dir(&share_dir.join(legacy), &dir);
    }
    ensure_dir(dir)
});

/// Profile to start on, set by the app itself when it restarts on another one.
pub const PROFILE_ENV_VAR: &str = "ST4G_PROFILE";

pub static LATEST_PROFILE_PATH: LazyLock<PathBuf> =
    LazyLock::new(|| DATA_LOCAL_DIR.join("latestProfile"));
pub static PROFILE_NAME: LazyLock<String> = LazyLock::new(|| {
    let val = match std::env::var(PROFILE_ENV_VAR) {
        // An explicit profile that can't be used is a user error: better to stop than to open
        // a different one
        Ok(val) if is_valid_profile_name(&val) => val,
        Ok(val) => panic!("Invalid profile name: '{}'", val),
        Err(_) => fs::read_to_string(&*LATEST_PROFILE_PATH)
            .ok()
            .map(|content| content.trim().to_string())
            .filter(|name| {
                let valid = is_valid_profile_name(name);
                if !valid {
                    warn!("Ignoring invalid latest profile '{}'", name);
                }
                valid
            })
            .inspect(|_| info!("Fetched latest profile from file"))
            .or_else(|| {
                std::env::var("USER")
                    .ok()
                    .filter(|u| is_valid_profile_name(u))
            })
            .unwrap_or_else(|| "default".into()),
    };

    info!("Starting '{}' profile", val);
    if let Err(e) = fs::write(&*LATEST_PROFILE_PATH, &val) {
        warn!("Could not save latest profile: {e}");
    }

    val
});
pub static PROFILES_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| ensure_dir(DATA_LOCAL_DIR.join("profiles")));
pub static PROFILE_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| ensure_dir(PROFILES_DIR.join(&*PROFILE_NAME)));

/// Package names used before each rename, newest first, kept to migrate existing user data.
pub static LEGACY_APP_NAMES: [&str; 2] = ["strength-tracker-rs", "garmin-tracker-rs"];

// Database block
pub static OLD_DB_FILE: LazyLock<PathBuf> = LazyLock::new(|| DATA_LOCAL_DIR.join("database.db"));
pub static DB_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    let val = PROFILE_DIR.join("database.db");
    // WAL mode: an unclean shutdown leaves the -wal and -shm files holding uncheckpointed commits
    for suffix in ["", "-wal", "-shm"] {
        migrate_to_profile(
            &PathBuf::from(format!("{}{suffix}", OLD_DB_FILE.display())),
            &PathBuf::from(format!("{}{suffix}", val.display())),
        );
    }
    val
});

// Logs block
pub static LOGS_DIR: LazyLock<PathBuf> = LazyLock::new(|| ensure_dir(DATA_LOCAL_DIR.join("logs")));
pub static LOG_FILE_MAX_SIZE: u128 = 1_024 * 1_024;
pub static LOG_FILE_ROTATION_STRATEGY: RotationStrategy = RotationStrategy::KeepSome(3);

// Pending files block: the downloaded files whose parse or import failed, in one subfolder per
// source (named after its serial). Uploads are encoded and sent from memory
pub static OLD_PENDING_FOLDER: LazyLock<PathBuf> = LazyLock::new(|| DATA_LOCAL_DIR.join("pending"));

pub static PENDING_FOLDER: LazyLock<PathBuf> = LazyLock::new(|| {
    let val = PROFILE_DIR.join("pending");
    migrate_to_profile(&OLD_PENDING_FOLDER, &val);
    val
});
pub static PENDING_DOWNLOAD_ACTIVITIES_FOLDER: LazyLock<PathBuf> =
    LazyLock::new(|| PENDING_FOLDER.join("download").join("activities"));
pub static PENDING_DOWNLOAD_WORKOUTS_FOLDER: LazyLock<PathBuf> =
    LazyLock::new(|| PENDING_FOLDER.join("download").join("workouts"));

#[repr(i32)]
pub enum ExitCodes {
    UdevError = 1,
    DbError = 2,
    SettingsError = 3,
    NoMainWindow = 4,
    TauriError = 5,
    RestartError = 6,
}

impl From<ExitCodes> for i32 {
    fn from(val: ExitCodes) -> Self {
        val as i32
    }
}

// UI block
pub static ICON_PATH: LazyLock<String> = LazyLock::new(|| {
    #[cfg(debug_assertions)]
    {
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("../../icons/icon.png")
            .display()
            .to_string()
    }

    #[cfg(not(debug_assertions))]
    {
        let icon = "/usr/share/icons/hicolor/128x128/apps/strength-coach-for-garmin.png";
        match APPDIR.as_deref() {
            Some(appdir) => format!("{}{icon}", appdir.display()),
            None => icon.to_string(),
        }
    }
});

/// Moves the pre-rename data dir to its new location, unless the new one already exists.
fn migrate_legacy_dir(legacy: &PathBuf, dir: &PathBuf) {
    if legacy.is_dir() && !dir.exists() {
        fs::rename(legacy, dir).unwrap_or_else(|e| {
            panic!(
                "Could not migrate {} to {}: {e}",
                legacy.display(),
                dir.display()
            )
        });
    }
}

/// Profile names become a folder name: plain ASCII, no hidden or relative (`.`, `..`) entries.
pub(crate) fn is_valid_profile_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Moves pre-profiles data into the profile, unless the profile already has its own copy.
fn migrate_to_profile(old: &PathBuf, new: &PathBuf) {
    if !old.exists() {
        return;
    }
    if new.exists() {
        warn!(
            "Not migrating {}: {} already exists",
            old.display(),
            new.display()
        );
        return;
    }
    match fs::rename(old, new) {
        Ok(()) => info!("Migrated {} to {}", old.display(), new.display()),
        Err(e) => warn!(
            "Could not migrate {} to {}: {e}",
            old.display(),
            new.display()
        ),
    }
}

/// Creates `dir` (and parents) if it doesn't exist yet, then returns it.
fn ensure_dir(dir: PathBuf) -> PathBuf {
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .unwrap_or_else(|e| panic!("Could not create directory {}: {e}", dir.display()));
    }
    dir
}
