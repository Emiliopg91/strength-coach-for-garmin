mod ai;
mod dao;
#[cfg(debug_assertions)]
pub mod debug;
mod dto;
mod fit;
mod garmin;
mod logic;
mod mcp;
pub mod pgo;
#[cfg(target_os = "linux")]
mod udev;
mod utils;

#[cfg(test)]
mod tests;

use std::{
    process::exit,
    sync::{Arc, RwLock, atomic::AtomicBool},
    time::Duration,
};

use rusqlite_orm::{
    database::{
        DatabasePool, DdlVersion,
        builder::{DatabaseConnectionBuilder, JournalMode, Synchronous},
    },
    ddls,
};
use tauri::{AppHandle, Manager, RunEvent, Runtime, WindowEvent};
use tauri_plugin_log::{
    Target, TargetKind,
    log::{LevelFilter, debug, error, info, warn},
};
use tauri_rs_ts_ipc::TsEvent;
#[cfg(target_os = "linux")]
use tokio::signal::unix::{SignalKind, signal};

use crate::{
    dto::app::Settings,
    garmin::connect::ConnectClient,
    garmin::mtp::MtpClient,
    logic::{
        activities::commands::{
            create_activity, delete_activity, download_activity, get_activities,
            get_activities_to_compare, get_activity_details, get_activity_draft, get_heatmap_data,
            get_muscle_sets, get_workout_draft, import_dropped_files, import_from_files,
            save_activity_notes, save_activity_sets, set_activity_feeling,
            set_activity_hide_report, set_activity_hide_stats, set_activity_rpe,
        },
        app::commands::{
            backup_profile, create_profile, get_environment, get_profile_name, get_profiles,
            get_translations, notify_frontend_ready, open_help, rename_profile, restore_profile,
            switch_profile, take_first_run,
        },
        assistant::{
            commands::{
                ask_assistant, assistant_export_ready, cancel_assistant,
                close_assistant_conversation, delete_assistant_memory,
                export_assistant_conversation, get_ai_providers, get_assistant_export,
                get_assistant_memories, select_ai_provider, suggest_assistant_title,
                update_ai_provider,
            },
            helpers::state::Assistant,
        },
        body::commands::{
            add_body_composition, delete_body_composition, delete_body_measurements,
            get_body_composition, get_body_measurements, get_health, get_nutrition,
            save_body_measurements, save_macros,
        },
        equipment::commands::{
            delete_equipment, delete_equipment_zone, get_equipment, get_equipment_zones,
            save_equipment, save_equipment_zone, set_exercise_loading,
        },
        exercises::{
            commands::{
                apply_progression_suggestion, available_any_progression_suggestions,
                dismiss_progression_suggestion, get_exercise_details, get_exercises,
                get_exercises_catalog, get_progression_status, get_progression_suggestion,
                get_suggestion_loading_issues, save_exercise_notes, set_exercise_progression,
                set_exercise_progression_parameters, set_exercise_unilateral,
                set_progression_status,
            },
            helpers::records::update_all_records,
        },
        garmin::commands::{
            connect_logged_user, connect_login, connect_logout, copy_logged_foods,
            delete_custom_food, delete_custom_meal, delete_logged_food, delete_recipe,
            get_custom_food_units, get_custom_foods, get_custom_meal, get_custom_meals,
            get_favorites, get_food_day, get_recent_foods, get_recipe, get_recipes,
            get_registered_devices, import_from_connect, import_from_device,
            import_health_from_connect, import_nutrition_from_connect, import_weight_from_connect,
            log_custom_meal, log_food, preload_favorites, preload_food_library, quick_add_food,
            save_custom_food, save_custom_meal, save_recipe, search_foods, send_to_connect,
            send_to_device, set_device_name, set_favorite_food, set_favorite_meal, suggest_foods,
            update_logged_food,
        },
        prompts::{
            commands::answer_prompt,
            helpers::requests::{AppPrompter, Prompts},
        },
        report::commands::{get_report_data, load_report, report_ready},
        user::commands::{get_settings, get_user, update_user_value},
        workouts::{
            commands::{
                add_planned_workout, delete_planned_workout, delete_workout, export_planning,
                export_workout, get_loading_issues, get_next_planned_workout,
                get_percent_load_bases, get_planned_workouts, get_unloadable_workouts,
                get_warmup_loads, get_workout_details, get_workout_list, import_workouts,
                load_workout_page, recalculate_workout_notes, reschedule_planned_workout,
                save_workout, set_workout_progression, set_workout_status, workout_print_ready,
            },
            helpers::plate_notes::refresh_loads,
        },
    },
    utils::events::{
        ActivitiesAdded, ActivityLocationUpdate, AddedWorkoutSteps, BodyCompositionAdded,
        ConnectLogged, DataChanged, DeviceConnected, DeviceDisconnected, DeviceDiscovered,
        FinishLoading, HealthAdded, NutritionAdded, ProgressionsAvailable, PromptRequested,
        StartLoading, UserChanged,
    },
    utils::{constants, single_instance::SingleInstance},
};

/// Shared handles to the app state, cloned into the background tasks the logic spawns.
pub type SettingsLock = Arc<RwLock<Settings>>;
/// Not behind a lock: the client only locks its session, never for the length of a request.
pub type ConnectHandle = Arc<ConnectClient>;
pub type MtpLock = Arc<tokio::sync::Mutex<MtpClient>>;
/// Whether this is the first start of the profile and nobody has asked about it yet.
pub type FirstRun = AtomicBool;

/// Opens and migrates the database and loads the settings and the Connect session. Connect sends
/// its prompts and login changes to the frontend of `app`.
fn initialize<R: Runtime>(
    app: &AppHandle<R>,
    prompts: &Prompts,
) -> (DatabasePool, Settings, ConnectClient) {
    debug!("Initializing database...");
    let builder = DatabaseConnectionBuilder::default()
        .location(constants::DB_FILE.clone())
        .busy_timeout(Duration::from_secs(8))
        .connection_timeout(Duration::from_secs(5))
        .pool_size(5)
        .min_idle(2)
        .enable_foreign_keys()
        // Commits don't wait for the disk; a power loss may lose the latest ones, never corrupt
        .journal_mode(JournalMode::Wal)
        .synchronous(Synchronous::Normal)
        // The app runs far more distinct statements than the default 16 a connection caches
        .statement_cache_capacity(128)
        // The whole database fits, instead of the default 2 MiB
        .cache_size_kib(16 * 1024);
    // Warns in the logs of the statements and commits worth a look, while developing
    #[cfg(debug_assertions)]
    let builder = builder.slow_statement_threshold(Duration::from_millis(50));
    match builder.build("gtrs") {
        Ok(database) => {
            // `setup` is synchronous and runs outside the async runtime, so it can wait here
            let settings = tauri::async_runtime::block_on(async {
                if let Err(e) = database.create_schema(&schema_ddls()).await {
                    error!("Could not initialize database: {}", e);
                    exit(constants::ExitCodes::DbError.into())
                }
                // Keeps the planner statistics current, analyzing only the tables that need it
                if let Err(e) = database
                    .run_in_connection(async |conn| Ok(conn.execute_batch("PRAGMA optimize;")?))
                    .await
                {
                    warn!("Could not optimize database: {}", e);
                }

                debug!("Loading settings...");
                let settings = Settings::load(&database).await;

                // Sets leave the 1RM window as days go by, and an update may change how the notes are
                // generated. Only the workouts that change are queued: they reach USB devices on
                // their next push and Connect with the pending uploads retried once logged in
                match database
                    .run_in_transaction(async |tx| Ok(refresh_loads(tx, None).await?))
                    .await
                {
                    Ok(changed) => info!(
                        "Refreshed the loads and notes of the workouts, {} changed",
                        changed.len()
                    ),
                    Err(e) => warn!(
                        "Could not refresh the loads and notes of the workouts: {}",
                        e
                    ),
                }

                #[cfg(debug_assertions)]
                let _ = database
                    .run_in_transaction(async |tx| Ok(update_all_records(tx).await?))
                    .await;

                settings
            });

            let connect = {
                let prompter = AppPrompter::new(prompts.clone(), app.clone());
                let app = app.clone();
                ConnectClient::new(
                    move |user| {
                        let _ = ConnectLogged(user).emit(&app);
                    },
                    prompter,
                )
            };
            (database, settings, connect)
        }
        Err(e) => {
            error!("Could not open database: {}", e);
            exit(constants::ExitCodes::DbError.into())
        }
    }
}

/// Schema DDLs sorted by version.
fn schema_ddls() -> Vec<DdlVersion> {
    let mut ddls = ddls!("../resources/ddl").to_vec();
    ddls.sort_by_key(|ddl| ddl.version);
    for ddl in &mut ddls {
        if ddl.version == 10 {
            (ddl.pre_fn, ddl.update_fn) =
                rusqlite_orm::migration_hooks!(update = update_all_records)
        }
    }
    ddls
}

/// Turns the end request of a new instance and Ctrl+C into a regular `app.exit(0)`, the signals
/// Windows doesn't have.
#[cfg(windows)]
fn listen_for_signals(app: &AppHandle) {
    {
        let app = app.clone();
        std::thread::spawn(move || {
            if utils::single_instance::wait_for_stop_request() {
                info!("Replaced by a new instance, shutting down...");
                app.exit(0);
            }
        });
    }

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match tokio::signal::ctrl_c().await {
            Ok(()) => {
                info!("Received Ctrl+C, shutting down...");
                app.exit(0);
            }
            Err(e) => error!("Could not listen for Ctrl+C: {e}"),
        }
    });
}

/// Turns SIGTERM/SIGINT/SIGHUP into a regular `app.exit(0)` so they are logged instead of killing the process.
#[cfg(target_os = "linux")]
fn listen_for_signals(app: &AppHandle) {
    for (kind, name) in [
        (SignalKind::terminate(), "SIGTERM"),
        (SignalKind::interrupt(), "SIGINT"),
        (SignalKind::hangup(), "SIGHUP"),
    ] {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            match signal(kind) {
                Ok(mut stream) => {
                    stream.recv().await;
                    info!("Received {}, shutting down...", name);
                    app.exit(0);
                }
                Err(e) => error!("Could not listen for {}: {}", name, e),
            }
        });
    }
}

// The commands the frontend invokes and the events it listens to: declares `invoke_handler()` and
// `bindings()`, the TypeScript bindings in `src/utils/backend`
tauri_rs_ts_ipc::ipc! {
    commands: [
        //Prompts
        answer_prompt,
        //Activities
        get_activities,
        get_activities_to_compare,
        get_activity_details,
        download_activity,
        delete_activity,
        get_workout_draft,
        get_activity_draft,
        create_activity,
        save_activity_notes,
        save_activity_sets,
        set_activity_rpe,
        set_activity_feeling,
        set_activity_hide_stats,
        set_activity_hide_report,
        import_from_files,
        get_heatmap_data,
        get_muscle_sets,
        //Exercises
        get_exercises,
        get_exercise_details,
        get_exercises_catalog,
        set_exercise_unilateral,
        set_exercise_progression,
        get_progression_suggestion,
        get_suggestion_loading_issues,
        apply_progression_suggestion,
        set_progression_status,
        dismiss_progression_suggestion,
        save_exercise_notes,
        set_exercise_progression_parameters,
        get_progression_status,
        available_any_progression_suggestions,
        //Equipment
        get_equipment,
        save_equipment,
        delete_equipment,
        get_equipment_zones,
        save_equipment_zone,
        delete_equipment_zone,
        set_exercise_loading,
        //Workouts
        get_workout_list,
        get_workout_details,
        get_loading_issues,
        get_unloadable_workouts,
        get_warmup_loads,
        set_workout_status,
        set_workout_progression,
        recalculate_workout_notes,
        export_planning,
        export_workout,
        import_workouts,
        save_workout,
        delete_workout,
        load_workout_page,
        workout_print_ready,
        get_planned_workouts,
        get_percent_load_bases,
        delete_planned_workout,
        add_planned_workout,
        reschedule_planned_workout,
        get_next_planned_workout,
        //Devices
        import_from_device,
        send_to_device,
        get_registered_devices,
        set_device_name,
        //App
        notify_frontend_ready,
        get_report_data,
        get_environment,
        open_help,
        get_settings,
        get_user,
        update_user_value,
        get_translations,
        get_profile_name,
        get_profiles,
        create_profile,
        take_first_run,
        rename_profile,
        switch_profile,
        backup_profile,
        restore_profile,
        //Body composition
        get_body_composition,
        get_health,
        get_nutrition,
        save_macros,
        add_body_composition,
        delete_body_composition,
        get_body_measurements,
        save_body_measurements,
        delete_body_measurements,
        //Report
        report_ready,
        load_report,
        //Connect
        import_from_connect,
        import_weight_from_connect,
        import_health_from_connect,
        import_nutrition_from_connect,
        get_food_day,
        search_foods,
        suggest_foods,
        get_recent_foods,
        get_favorites,
        preload_favorites,
        preload_food_library,
        set_favorite_food,
        set_favorite_meal,
        get_recipes,
        get_recipe,
        save_recipe,
        delete_recipe,
        get_custom_foods,
        get_custom_food_units,
        save_custom_food,
        delete_custom_food,
        get_custom_meals,
        get_custom_meal,
        save_custom_meal,
        delete_custom_meal,
        log_custom_meal,
        log_food,
        quick_add_food,
        update_logged_food,
        delete_logged_food,
        copy_logged_foods,
        connect_logged_user,
        connect_logout,
        connect_login,
        send_to_connect,
        //Assistant
        get_ai_providers,
        select_ai_provider, suggest_assistant_title,
        update_ai_provider,
        get_assistant_memories,
        delete_assistant_memory,
        ask_assistant,
        cancel_assistant,
        close_assistant_conversation,
        export_assistant_conversation,
        get_assistant_export,
        assistant_export_ready,
    ],
    events: [
        ActivitiesAdded,
        ActivityLocationUpdate,
        AddedWorkoutSteps,
        BodyCompositionAdded,
        ConnectLogged,
        HealthAdded,
        NutritionAdded,
        DataChanged,
        DeviceConnected,
        DeviceDisconnected,
        DeviceDiscovered,
        FinishLoading,
        ProgressionsAvailable,
        PromptRequested,
        StartLoading,
        UserChanged,
    ],
}

/// Boots the Tauri app: acquires the single-instance lock, opens/migrates the DB, loads settings, and registers commands.
pub fn run(log_level: LevelFilter) {
    SingleInstance::acquire();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(LevelFilter::Warn)
                .level_for(constants::LIB_NAME.clone(), log_level)
                .level_for("command", log_level)
                .level_for("rusqlite_orm", log_level)
                // The audit of the MCP server is always kept, with or without -v
                .level_for(mcp::audit::TARGET, LevelFilter::Info)
                .clear_targets()
                // The audit of the MCP server goes to a file of its own, apart from the app log
                .target(
                    Target::new(TargetKind::Folder {
                        path: constants::LOGS_DIR.clone(),
                        file_name: None,
                    })
                    .filter(|metadata| metadata.target() != mcp::audit::TARGET),
                )
                .target(
                    Target::new(TargetKind::Folder {
                        path: constants::LOGS_DIR.clone(),
                        file_name: Some(constants::AUDIT_LOG_FILE_NAME.to_string()),
                    })
                    .filter(|metadata| metadata.target() == mcp::audit::TARGET),
                )
                .target(
                    Target::new(TargetKind::Stdout).format(|out, message, _record| {
                        let message = message.to_string();
                        let char_count = message.chars().count();
                        let message = if char_count > 1000 {
                            let truncated: String = message.chars().take(1000).collect();
                            format!("{}... and {} more", truncated, char_count - 1000)
                        } else {
                            message
                        };

                        out.finish(format_args!("{}", message))
                    }),
                )
                .max_file_size(constants::LOG_FILE_MAX_SIZE)
                .rotation_strategy(constants::LOG_FILE_ROTATION_STRATEGY.clone())
                .format(|out, message, record| {
                    let mut target = record.target();
                    target = if target.len() > 30 {
                        &target[target.len() - 30..]
                    } else {
                        target
                    };

                    out.finish(format_args!(
                        "[{}][{:<30}][{:<5.5}] {}",
                        chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                        target,
                        record.level().to_string(),
                        message
                    ))
                })
                .build(),
        )
        .setup(move |app| {
            info!(
                "Starting {} v{} with PID {}",
                *constants::APP_NAME,
                *constants::APP_VERSION,
                *constants::PID
            );
            // The profile was picked before the log, which lives in its folder, was open
            info!(
                "Profile '{}' at {}",
                *constants::PROFILE_NAME,
                constants::PROFILE_DIR.display()
            );
            // Shared by every profile, so they can't be moved to one
            if constants::OLD_LOGS_DIR.exists() {
                match std::fs::remove_dir_all(&*constants::OLD_LOGS_DIR) {
                    Ok(()) => info!("Deleted the logs from before profiles kept their own"),
                    Err(e) => warn!("Could not delete the old logs folder: {e}"),
                }
            }

            utils::autostart::remove_entry();

            let prompts = Prompts::default();
            // Opening the database creates it, so it is only missing on the first start
            app.manage(FirstRun::new(!constants::DB_FILE.exists()));
            let (database, settings, connect) = initialize(app.handle(), &prompts);

            listen_for_signals(app.handle());

            let app_handle = app.handle().clone();
            let window = app_handle.get_webview_window("main");
            if let Some(window) = window {
                window.on_window_event(move |event| {
                    if let WindowEvent::DragDrop(event) = event
                        && let tauri::DragDropEvent::Drop { paths, position: _ } = event
                    {
                        let paths: Vec<_> = paths
                            .iter()
                            .filter(|p| p.display().to_string().to_lowercase().ends_with(".fit"))
                            .cloned()
                            .collect();

                        info!("Dropped {} .fit files: {:?}", paths.len(), paths);

                        let app_handle = app_handle.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = import_dropped_files(&app_handle, paths).await;
                        });
                    }
                });
            }

            app.manage(prompts);
            let settings = SettingsLock::new(RwLock::new(settings));
            app.manage(database);
            app.manage(settings);
            app.manage(ConnectHandle::new(connect));
            app.manage(MtpLock::new(tokio::sync::Mutex::new(MtpClient::default())));
            app.manage(Assistant::default());
            mcp::listen(app.handle().clone());
            ai::providers::copilot::remove_homes();

            debug!("Setup finished");
            Ok(())
        })
        .invoke_handler(invoke_handler())
        .build(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("Error while running tauri application {}", e);
            exit(constants::ExitCodes::TauriError.into())
        })
        .run(|app, event| {
            if let RunEvent::Exit = event {
                // Tauri ends the process without dropping the managed state: closing the pool lets
                // SQLite checkpoint the WAL and remove the -wal and -shm files
                tauri::async_runtime::block_on(app.state::<DatabasePool>().close());
                mcp::remove_config_file();
                ai::providers::copilot::remove_homes();
                info!(
                    "Stopped {} v{}",
                    *constants::APP_NAME,
                    *constants::APP_VERSION
                )
            }
        });
}
