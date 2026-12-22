pub mod commands;

use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::info;

use crate::{
    SettingsLock,
    dao::{body_metric::BodyMetric, daily_health::DailyHealth},
    dto::{
        body_metrics::{BodyMetricListItem, DailyHealthItem},
        notifications::{NotificationDefinition, NotificationKind},
    },
    logic::{report_error, settings_language},
    utils::notifications::show_notification,
    utils::translations::translate,
};

/// Returns all logged body measurements, newest first.
pub async fn get_body_measures(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<BodyMetricListItem>, String> {
    info!("Getting body measures list...");

    pool.run_in_connection(async move |conn| {
        Ok(BodyMetric::get_by_range(conn, None)
            .await?
            .iter()
            .map(BodyMetricListItem::from)
            .collect::<Vec<_>>())
    })
    .await
    .inspect(|res| info!("Retrieved {} measures", res.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_body_measures_list",
            "Error getting measures list",
        )
    })
}

/// Returns the daily health metrics downloaded from Connect, newest first.
pub async fn get_daily_health(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<DailyHealthItem>, String> {
    info!("Getting daily health metrics...");

    pool.run_in_connection(async move |conn| {
        Ok(DailyHealth::get_by_range(conn, None)
            .await?
            .iter()
            .map(DailyHealthItem::from)
            .collect::<Vec<_>>())
    })
    .await
    .inspect(|res| info!("Retrieved {} days of health metrics", res.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_daily_health_list",
            "Error getting the daily health metrics",
        )
    })
}

/// Inserts a new body measurement entry.
pub async fn add_body_measures(
    pool: &DatabasePool,
    settings: &SettingsLock,
    measures: BodyMetricListItem,
) -> Result<(), String> {
    info!("Adding body measures list...");

    let res = BodyMetric::insert(
        pool,
        &mut BodyMetric::try_from(&measures).map_err(|e| e.to_string())?,
    )
    .await;

    match res {
        Ok(_) => {
            info!("Measures added succesfully");
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_adding_body_measures",
            "Error adding measures",
        )),
    }
}

/// Deletes the body measurement logged on `date`, if any.
pub async fn delete_body_metric(
    pool: &DatabasePool,
    settings: &SettingsLock,
    date: u32,
) -> Result<(), String> {
    let res = BodyMetric::delete_on(pool, date).await;

    let lang = settings_language(settings);
    match res {
        Ok(_) => {
            info!("Measures deleted succesfully");
            show_notification(NotificationDefinition {
                title: translate("ok_delete_body_entry", lang),
                body: String::new(),
                kind: NotificationKind::Temporal,
            });
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_deleting_body_measures",
            "Error deleting measures",
        )),
    }
}
