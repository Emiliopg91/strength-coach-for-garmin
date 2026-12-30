mod activity_names;
mod activity_queue;
mod additional_data;
#[cfg(target_os = "linux")]
mod appimage;
mod assistant_conversations;
mod assistant_memory;
mod assistant_providers;
#[cfg(target_os = "linux")]
mod autostart;
mod backup;
mod batch_queries;
// On Windows the generator names the sources with backslashes
#[cfg(not(windows))]
mod bindings;
mod codex;
mod commands;
mod common;
mod connect;
mod connect_edits;
mod connectivity;
mod copilot;
mod create_activity;
mod credentials;
mod custom_foods;
mod custom_meals;
mod device_sync;
mod dto;
mod health;
mod nutrition;
// The dump tool only exists in debug builds
#[cfg(debug_assertions)]
mod dump;
mod equipment;
mod exercise_notes;
mod fit_writer;
mod generic_exercises;
mod heart_rate;
mod help;
mod home;
mod import;
mod intensity;
mod loading_issues;
mod mcp;
mod mtp;
mod notes;
mod parser;
mod percent_loads;
mod plate_notes;
mod plates;
mod progressions;
mod prs;
mod recipes;
mod save_paths;
mod schedule;
mod schema;
mod settings;
mod translations;
mod weight;
mod workload;
mod workout_push;
