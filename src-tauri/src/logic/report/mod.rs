pub mod commands;
pub mod helpers;

use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::info;

use crate::{
    SettingsLock,
    dao::user::User,
    dto::report::{ReportData, ReportUser},
    logic::{report::helpers::data::report_data, report_error, settings_language},
    utils::{constants, translations::translate},
};

/// Gathers everything the report needs for the `[from, to]` range, reusing the commands' DB logic on one connection.
pub async fn get_report_data(
    pool: &DatabasePool,
    settings: &SettingsLock,
    from: u32,
    to: u32,
) -> Result<ReportData, String> {
    info!("Getting report data...");
    let lang = settings_language(settings);

    let user = User::get(pool).await;
    let res = pool
        .run_in_connection(async move |conn| Ok(report_data(conn, from, to).await?))
        .await
        .map(|mut data| {
            data.user = ReportUser {
                name: constants::PROFILE_NAME.clone(),
                gender: user.gender,
                birth_date: user.birth_date,
                height: user.height,
            };
            // Listed by name, which depends on the language
            data.exercises
                .sort_by_key(|e| translate(&format!("exercise_{}_{}", e.category, e.id), lang));
            data
        });

    res.inspect(|data| {
        info!(
            "Retrieved report data: {} activities, {} exercises, {} body composition",
            data.activities.len(),
            data.exercises.len(),
            data.body_composition.len()
        )
    })
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_report_data",
            "Error getting report data",
        )
    })
}
