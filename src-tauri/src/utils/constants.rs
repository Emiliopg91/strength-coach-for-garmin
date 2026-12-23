use std::{fs, path::PathBuf, sync::LazyLock};

use semver::Version;
use tauri_plugin_log::{
    RotationStrategy,
    log::{info, warn},
};

#[cfg(all(target_os = "linux", not(debug_assertions)))]
use crate::utils::appimage::APPDIR;
use crate::utils::translations::Languages;

// App block
/// Windows shows the name the app is registered with instead.
#[cfg(target_os = "linux")]
pub static APP_TITLE: &str = "Strength Coach for Garmin";
/// The `identifier` of tauri.conf.json, which the Windows installer registers the app under.
#[cfg(windows)]
pub static WINDOWS_APP_ID: &str = "com.emiliopg91.strength-coach-for-garmin";
pub static APP_NAME: LazyLock<String> = LazyLock::new(|| env!("CARGO_PKG_NAME").to_string());
pub static APP_VERSION: LazyLock<String> = LazyLock::new(|| env!("CARGO_PKG_VERSION").to_string());
pub static APP_SEM_VERSION: LazyLock<Version> =
    LazyLock::new(|| Version::parse(&APP_VERSION).unwrap());
pub static LIB_NAME: LazyLock<String> =
    LazyLock::new(|| format!("{}_lib", APP_NAME.replace('-', "_")));
pub static PID: LazyLock<u32> = LazyLock::new(std::process::id);
pub static LOCK_FILE: LazyLock<PathBuf> =
    LazyLock::new(|| runtime_dir().join(format!("{}.lock", *APP_NAME)));
/// Holds the PID of the running instance. The lock file itself, except on Windows, where nobody else
/// can read a locked file.
pub static PID_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    if cfg!(windows) {
        LOCK_FILE.with_extension("pid")
    } else {
        LOCK_FILE.clone()
    }
});
pub static URL: &str =
    "https://api.github.com/repos/Emiliopg91/strength-coach-for-garmin/releases/latest";

/// Wiki of the app, published from the `wiki` folder of the repository.
pub const WIKI_URL: &str = "https://github.com/Emiliopg91/strength-coach-for-garmin/wiki";

#[cfg(target_os = "linux")]
pub static RULE_FILE: &str = "/etc/udev/rules.d/99-strength-coach-for-garmin.rules";
/// Rules files written by releases prior to each rename, removed when the new one is written.
#[cfg(target_os = "linux")]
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
    let mut lang_var = system_locale().unwrap_or_else(|| "C".to_string());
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
    LazyLock::new(|| env_dir(if cfg!(windows) { "USERPROFILE" } else { "HOME" }));
pub static DATA_LOCAL_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let share_dir = if cfg!(windows) {
        env_dir("LOCALAPPDATA")
    } else {
        HOME_DIR.join(".local").join("share")
    };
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
    // An explicit profile is not saved as the latest one, so it doesn't stick to later runs.
    // Profile switches save it themselves before restarting on it
    let (val, save) = match std::env::var(PROFILE_ENV_VAR) {
        // An explicit profile that can't be used is a user error: better to stop than to open
        // a different one
        Ok(val) if is_valid_profile_name(&val) => (val, false),
        Ok(val) => panic!("Invalid profile name: '{}'", val),
        Err(_) => (
            fs::read_to_string(&*LATEST_PROFILE_PATH)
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
                    std::env::var(if cfg!(windows) { "USERNAME" } else { "USER" })
                        .ok()
                        .filter(|u| is_valid_profile_name(u))
                })
                .unwrap_or_else(|| "default".into()),
            true,
        ),
    };

    info!("Starting '{}' profile", val);
    if save && let Err(e) = fs::write(&*LATEST_PROFILE_PATH, &val) {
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
// Each profile keeps its own logs, with its data. Those before were in the data folder, shared
// by every profile, and are deleted on start
pub static OLD_LOGS_DIR: LazyLock<PathBuf> = LazyLock::new(|| DATA_LOCAL_DIR.join("logs"));
pub static LOGS_DIR: LazyLock<PathBuf> = LazyLock::new(|| ensure_dir(PROFILE_DIR.join("logs")));
/// Name of the log files of the MCP audit, beside the app log.
pub const AUDIT_LOG_FILE_NAME: &str = "mcp-audit";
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
    #[cfg_attr(windows, allow(dead_code))]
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
/// Icon of the notifications. On Windows they take that of the app they are registered under.
#[cfg(target_os = "linux")]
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

/// Folder the environment variable `name` holds.
fn env_dir(name: &str) -> PathBuf {
    std::env::var_os(name)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("Could not get the {name} folder"))
}

/// Folder for the files that only matter while the app runs. Windows has none, so they are kept
/// with the data.
pub(crate) fn runtime_dir() -> PathBuf {
    if cfg!(windows) {
        DATA_LOCAL_DIR.clone()
    } else {
        env_dir("XDG_RUNTIME_DIR")
    }
}

/// Locale of the user, as `es_ES.UTF-8`.
#[cfg(not(windows))]
fn system_locale() -> Option<String> {
    std::env::var("LANG").ok()
}

/// Locale of the user, with the `_` of the other systems: `es_ES`.
#[cfg(windows)]
fn system_locale() -> Option<String> {
    use windows::Win32::Globalization::GetUserDefaultLocaleName;

    // LOCALE_NAME_MAX_LENGTH
    let mut name = [0; 85];
    // Includes the terminating null
    let len = unsafe { GetUserDefaultLocaleName(&mut name) };
    let len = usize::try_from(len).ok()?.checked_sub(1)?;
    Some(String::from_utf16_lossy(&name[..len]).replace('-', "_"))
}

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

/// Profile names become a folder name: plain ASCII, no hidden or relative (`.`, `..`) entries, nor
/// on Windows those it changes or reserves.
pub(crate) fn is_valid_profile_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !(cfg!(windows) && (name.ends_with('.') || is_windows_device(name)))
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Whether Windows takes the file name `name` as a device, like `NUL` or `com1.txt`.
pub(crate) fn is_windows_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || stem
            .strip_prefix("COM")
            .or_else(|| stem.strip_prefix("LPT"))
            .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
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
