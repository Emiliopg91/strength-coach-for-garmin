use std::path::{Path, PathBuf};

use chrono::Local;
use rusqlite_orm::database::{DatabasePool, builder::DatabaseConnectionBuilder};
use tauri_plugin_log::log::{error, info, warn};
use tokio::{fs, io::AsyncReadExt};

use crate::{
    MtpLock, SettingsLock,
    dto::notifications::{NotificationDefinition, NotificationKind},
    logic::{
        app::helpers::profiles::restart, notifications::show_notification, report_error,
        settings_language,
    },
    schema_ddls,
    utils::{
        constants,
        translations::{Languages, translate, translate_and_replace},
    },
};

/// Extension of the backup files: plain SQLite databases.
pub const BACKUP_EXTENSION: &str = "db";

/// Why a file can't be restored, as a translation key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidBackup {
    /// Not a database of the app, or a damaged one.
    NotABackup,
    /// Made by a newer version of the app, with a schema this one doesn't know.
    TooNew,
}

impl InvalidBackup {
    fn translation_key(self) -> &'static str {
        match self {
            InvalidBackup::NotABackup => "backup_not_valid",
            InvalidBackup::TooNew => "backup_too_new",
        }
    }
}

/// Where the backup of the current profile is offered to be saved: `<date> <backup> <profile>.db`
/// in the home dir.
pub fn default_backup_file(settings: &SettingsLock) -> PathBuf {
    constants::HOME_DIR.join(format!(
        "{} {} {}.{BACKUP_EXTENSION}",
        Local::now().format("%Y-%m-%d"),
        translate("backup", settings_language(settings)),
        constants::PROFILE_NAME.as_str()
    ))
}

/// Writes a copy of the database of the current profile at `file`, replacing it if it exists, and
/// notifies the path. The copy holds every committed change, even those still in the WAL file, and
/// `file` is only replaced once the copy is complete.
pub async fn backup_profile(
    pool: &DatabasePool,
    settings: &SettingsLock,
    file: PathBuf,
) -> Result<(), String> {
    let error = |e: String| report_error(e, settings, "error_backup", "Error saving backup");
    let lang = settings_language(settings);

    let partial = sibling(&file, ".part");
    remove_database_files(&partial).await;
    pool.vacuum_into(&partial)
        .await
        .map_err(|e| error(e.to_string()))?;
    if let Err(e) = fs::rename(&partial, &file).await {
        remove_database_files(&partial).await;
        return Err(error(e.to_string()));
    }

    info!("Saved backup at {}", file.display());
    show_notification(NotificationDefinition {
        title: translate("ok_backup", lang),
        body: translate_and_replace("export_file_path", &[&file.display().to_string()], lang),
        kind: NotificationKind::Temporal,
    });
    Ok(())
}

/// Replaces the database of the current profile with the backup at `file` and restarts the app on
/// it. Only returns on an error found before closing the database, which leaves it untouched.
///
/// The backup is copied next to the database and checked there, migrated if it comes from an older
/// version, so a wrong file is rejected before anything changes. The replaced database is kept as
/// `database.db.before-restore`, overwriting the one of an earlier restore.
pub async fn restore_profile(
    pool: &DatabasePool,
    settings: &SettingsLock,
    mtp: &MtpLock,
    file: PathBuf,
) -> Result<(), String> {
    let error = |e: String| {
        report_error(
            e,
            settings,
            "error_backup_restore",
            "Error restoring backup",
        )
    };
    let lang = settings_language(settings);

    let staged = sibling(&constants::DB_FILE, ".restore");
    remove_database_files(&staged).await;
    if let Err(e) = fs::copy(&file, &staged).await {
        return Err(error(e.to_string()));
    }
    if let Err(e) = prepare_backup(&staged, lang).await {
        remove_database_files(&staged).await;
        return Err(error(e));
    }

    // A device sync writes the database: wait for it, and keep any new one from starting until the
    // restart
    info!("Waiting for device operations to finish...");
    let _mtp = mtp.lock().await;

    info!("Closing database...");
    pool.close().await;

    // The database can't be reopened from here on, so the app restarts whatever happens
    let current = constants::PROFILE_NAME.as_str();
    let previous = sibling(&constants::DB_FILE, ".before-restore");
    remove_database_files(&previous).await;
    if let Err(e) = fs::rename(&*constants::DB_FILE, &previous).await {
        error!("Could not set the current database aside, restarting on it: {e}");
        remove_database_files(&staged).await;
        restart(current);
    }
    if let Err(e) = fs::rename(&staged, &*constants::DB_FILE).await {
        error!("Could not put the backup in place, restarting on the previous database: {e}");
        if let Err(e) = fs::rename(&previous, &*constants::DB_FILE).await {
            error!("Could not put the previous database back: {e}");
        }
        restart(current);
    }

    info!("Restored backup {}", file.display());
    restart(current)
}

/// Checks that the database at `path` is a backup this version can restore, then migrates it to the
/// current schema. The error comes translated, to be shown as is.
pub async fn prepare_backup(path: &Path, lang: Languages) -> Result<(), String> {
    let invalid = |reason: InvalidBackup| translate(reason.translation_key(), lang);

    // Without the header, opening it would only fail once the pool gives up on its connections
    if !is_sqlite(path).await {
        warn!("Not a backup: not a SQLite database");
        return Err(invalid(InvalidBackup::NotABackup));
    }

    let db = DatabaseConnectionBuilder::default()
        .location(path)
        .pool_size(1)
        .min_idle(1)
        .build("backup")
        .map_err(|e| {
            warn!("Could not open the backup: {e}");
            invalid(InvalidBackup::NotABackup)
        })?;

    let res = match check_backup(&db).await {
        Ok(()) => db.create_schema(&schema_ddls()).await.map_err(|e| {
            warn!("Could not migrate the backup: {e}");
            invalid(InvalidBackup::NotABackup)
        }),
        Err(reason) => Err(invalid(reason)),
    };
    db.close().await;
    res
}

/// Whether `db` is a sound database of the app, from this version or an older one.
async fn check_backup(db: &DatabasePool) -> Result<(), InvalidBackup> {
    let (version, check) = db
        .run_in_connection(async |conn| {
            let version: u16 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
            let check: String = conn.pragma_query_value(None, "quick_check", |r| r.get(0))?;
            Ok((version, check))
        })
        .await
        .map_err(|e| {
            warn!("Could not read the backup: {e}");
            InvalidBackup::NotABackup
        })?;

    // Any database of the app has its schema version set; another SQLite file doesn't
    if version == 0 || check != "ok" {
        warn!("Not a backup: schema version {version}, check '{check}'");
        return Err(InvalidBackup::NotABackup);
    }
    let latest = schema_ddls().last().map_or(0, |ddl| ddl.version);
    if version > latest {
        warn!("Backup of schema version {version}, newer than {latest}");
        return Err(InvalidBackup::TooNew);
    }
    Ok(())
}

/// Whether the file at `path` starts with the header of a SQLite database.
async fn is_sqlite(path: &Path) -> bool {
    const HEADER: &[u8; 16] = b"SQLite format 3\0";

    let mut start = [0; HEADER.len()];
    match fs::File::open(path).await {
        Ok(mut file) => file.read_exact(&mut start).await.is_ok() && &start == HEADER,
        Err(_) => false,
    }
}

/// `path` with `suffix` appended to its name.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Removes the database at `path` along with any journal SQLite left next to it.
async fn remove_database_files(path: &Path) {
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let _ = fs::remove_file(sibling(path, suffix)).await;
    }
}
