//! MCP server over stdio, so Claude (Desktop, Code) can read the training data of a profile:
//! `strength-coach-for-garmin --mcp [--profile <name>]`. It opens the database read only and runs
//! no migrations, so it can run while the app is open. Nothing but the protocol goes to stdout.

mod output;
mod server;

use std::{path::PathBuf, time::Duration};

use rmcp::{ServiceExt, transport::stdio};
use rusqlite_orm::database::{
    DatabasePool,
    builder::{DatabaseConnectionBuilder, JournalMode},
};

use crate::{
    dto::app::Settings,
    mcp::{output::Units, server::CoachServer},
    schema_ddls,
    utils::constants,
};

/// Runs the server until the client closes stdin, returning the exit code. `args` are those after
/// `--mcp`.
pub fn run_from_cli(args: &[String]) -> i32 {
    let db_file = match select_profile(args) {
        Ok(db_file) => db_file,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("Could not start the async runtime: {e}");
            return 1;
        }
    };
    match runtime.block_on(serve(db_file)) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// Database of the profile of `--profile <name>`, else of the one the app opened last. Found
/// without the app's own resolution, which saves the latest profile and moves the files of old
/// versions: this mode writes nothing.
fn select_profile(args: &[String]) -> Result<PathBuf, String> {
    let name = match args.iter().position(|a| a == "--profile") {
        Some(i) => args
            .get(i + 1)
            .cloned()
            .ok_or("--profile needs the name of a profile")?,
        None => std::fs::read_to_string(&*constants::LATEST_PROFILE_PATH)
            .map(|n| n.trim().to_string())
            .map_err(|_| "No profile opened yet: pass --profile <name>")?,
    };
    if !constants::is_valid_profile_name(&name) {
        return Err(format!("Invalid profile name '{name}'"));
    }
    let db_file = constants::DATA_LOCAL_DIR
        .join("profiles")
        .join(&name)
        .join("database.db");
    if !db_file.exists() {
        return Err(format!("The profile '{name}' has no database"));
    }
    Ok(db_file)
}

async fn serve(db_file: PathBuf) -> Result<(), String> {
    let pool = open_database(db_file).await?;
    let settings = Settings::load(&pool).await;
    let server = CoachServer::new(pool, Units::new(&settings));
    let service = server
        .serve(stdio())
        .await
        .map_err(|e| format!("Could not start the MCP server: {e}"))?;
    service
        .waiting()
        .await
        .map_err(|e| format!("The MCP server failed: {e}"))?;
    Ok(())
}

/// The database of the profile, read only, if its schema is the one this version expects.
async fn open_database(db_file: PathBuf) -> Result<DatabasePool, String> {
    let pool = DatabaseConnectionBuilder::default()
        .location(db_file)
        .busy_timeout(Duration::from_secs(8))
        .connection_timeout(Duration::from_secs(5))
        // A single connection, so the read-only pragma covers every query
        .pool_size(1)
        .min_idle(1)
        .journal_mode(JournalMode::Wal)
        .build("mcp")
        .map_err(|e| format!("Could not open the database: {e}"))?;

    let expected = schema_ddls().iter().map(|d| d.version).max().unwrap_or(0);
    let version: u16 = pool
        .run_in_connection(async |conn| {
            conn.execute_batch("PRAGMA query_only = ON;")?;
            Ok(conn.pragma_query_value(None, "user_version", |r| r.get(0))?)
        })
        .await
        .map_err(|e| format!("Could not read the database: {e}"))?;
    if version != expected {
        return Err(format!(
            "The database is at version {version} and this version of the app expects \
             {expected}: open the app once to update it"
        ));
    }
    Ok(pool)
}
