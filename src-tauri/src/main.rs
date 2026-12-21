// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::exit;

use tauri_plugin_log::log::LevelFilter;

/// Binary entrypoint: handles the debug-only options, sets up env vars, and hands off to `run()`.
fn main() {
    let args: Vec<_> = std::env::args().collect();

    // Read-only MCP server over stdio, run by MCP clients such as Claude Code or Claude Desktop
    if args.get(1).map(String::as_str) == Some("--mcp") {
        exit(strength_coach_for_garmin_lib::mcp::run_from_cli(&args[2..]));
    }

    // Run by `just pgo` on an instrumented release build
    if args.get(1).map(String::as_str) == Some("--pgo-workload") {
        exit(strength_coach_for_garmin_lib::pgo::run_from_cli(
            args.get(2),
        ));
    }

    #[cfg(debug_assertions)]
    {
        if let Some(code) = strength_coach_for_garmin_lib::debug::run_option(&args) {
            exit(code);
        }
        // Debug runs regenerate the TypeScript bindings
        if std::env::var("IN_DEBUG").is_err() {
            strength_coach_for_garmin_lib::bindings().export();
        }
    }

    let log_level: LevelFilter = if args.iter().any(|a| a == "-v") {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };

    strength_coach_for_garmin_lib::run(log_level);
}
