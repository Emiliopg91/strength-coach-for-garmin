//! MCP server, so Claude (Desktop, Code, the assistant of the app) can read the training data of a
//! profile. Clients run `strength-coach-for-garmin --mcp [--profile <name>]` and talk to it over
//! stdio. Nothing but the protocol goes to stdout.
//!
//! If the app is running on that profile, `--mcp` only passes the messages on to it, through its
//! local [`endpoint`], and the app answers with its own state. Else it serves them itself, with the
//! database opened read only and without migrations.

mod endpoint;
mod output;
mod server;

use std::{
    path::PathBuf,
    pin::pin,
    sync::{Arc, RwLock},
    time::Duration,
};

use futures_util::future::{Either, select};
use rmcp::{ServiceExt, transport::stdio};
use rusqlite_orm::database::{
    DatabasePool,
    builder::{DatabaseConnectionBuilder, JournalMode},
};
use tauri_plugin_log::log::{debug, warn};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};

use crate::{
    SettingsLock, dto::app::Settings, mcp::server::CoachServer, schema_ddls, utils::constants,
};

/// Serves MCP to the programs of the user while the app runs, through its local endpoint.
pub(crate) fn listen(pool: DatabasePool, settings: SettingsLock) {
    tauri::async_runtime::spawn(async move {
        let res = endpoint::listen(|stream| {
            let server = CoachServer::new(pool.clone(), settings.clone());
            tauri::async_runtime::spawn(async move {
                debug!("MCP client connected");
                match server.serve(stream).await {
                    Ok(service) => {
                        let _ = service.waiting().await;
                        debug!("MCP client disconnected");
                    }
                    Err(e) => warn!("Could not start an MCP session: {e}"),
                }
            });
        })
        .await;
        if let Err(e) = res {
            warn!("Could not serve MCP to other programs: {e}");
        }
    });
}

/// Runs the server until the client closes stdin, returning the exit code. `args` are those after
/// `--mcp`.
pub fn run_from_cli(args: &[String]) -> i32 {
    let (profile, db_file) = match select_profile(args) {
        Ok(selected) => selected,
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
    let res = runtime.block_on(async {
        match endpoint::connect(&profile).await {
            Some(stream) => relay(stream).await,
            None => serve(db_file).await,
        }
    });
    // Reading stdin blocks a thread, that dropping the runtime would wait for
    runtime.shutdown_background();
    match res {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// Passes the messages between the client, on stdio, and the app, on `stream`, until the app
/// closes the connection: after the client closes stdin, or when the app ends.
async fn relay(stream: impl AsyncRead + AsyncWrite) -> Result<(), String> {
    let (mut from_app, mut to_app) = tokio::io::split(stream);
    let requests = async {
        tokio::io::copy(&mut tokio::io::stdin(), &mut to_app).await?;
        to_app.shutdown().await
    };
    let replies = async {
        let mut stdout = tokio::io::stdout();
        tokio::io::copy(&mut from_app, &mut stdout).await?;
        stdout.flush().await
    };
    let res = match select(pin!(requests), pin!(replies)).await {
        Either::Left((res, replies)) => match res {
            Ok(()) => replies.await,
            Err(e) => Err(e),
        },
        Either::Right((res, _)) => res,
    };
    res.map_err(|e| format!("Lost the connection with the app: {e}"))
}

/// Database of the profile of `--profile <name>`, else of the one the app opened last. Found
/// without the app's own resolution, which saves the latest profile and moves the files of old
/// versions: this mode writes nothing.
fn select_profile(args: &[String]) -> Result<(String, PathBuf), String> {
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
    Ok((name, db_file))
}

async fn serve(db_file: PathBuf) -> Result<(), String> {
    let pool = open_database(db_file).await?;
    let settings = Settings::load(&pool).await;
    let server = CoachServer::new(pool, Arc::new(RwLock::new(settings)));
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
