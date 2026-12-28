pub mod commands;

use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::info;

use crate::{
    SettingsLock,
    dao::body::{
        composition::BodyComposition, health::Health, measurement::BodyMeasurement,
        nutrition::Nutrition,
    },
    dto::{
        body::{BodyCompositionItem, BodyMeasurementsItem, HealthItem, NutritionItem},
        notifications::{NotificationDefinition, NotificationKind},
    },
    logic::{report_error, settings_language},
    utils::notifications::show_notification,
    utils::translations::translate,
};

/// Returns every body composition entry, newest first.
pub async fn get_body_composition(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<BodyCompositionItem>, String> {
    info!("Getting body composition...");

    pool.run_in_connection(async move |conn| {
        Ok(BodyComposition::get_by_range(conn, None)
            .await?
            .iter()
            .map(BodyCompositionItem::from)
            .collect::<Vec<_>>())
    })
    .await
    .inspect(|res| info!("Retrieved {} entries of body composition", res.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_body_composition_list",
            "Error getting the body composition",
        )
    })
}

/// Returns the daily health metrics downloaded from Connect, newest first.
pub async fn get_health(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<HealthItem>, String> {
    info!("Getting daily health metrics...");

    pool.run_in_connection(async move |conn| {
        Ok(Health::get_by_range(conn, None)
            .await?
            .iter()
            .map(HealthItem::from)
            .collect::<Vec<_>>())
    })
    .await
    .inspect(|res| info!("Retrieved {} days of health metrics", res.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_health_list",
            "Error getting the daily health metrics",
        )
    })
}

/// Returns the calories and macronutrients of the days with any data, newest first: those the user
/// entered over those downloaded from Connect.
pub async fn get_nutrition(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<NutritionItem>, String> {
    info!("Getting daily nutrition...");

    pool.run_in_connection(async move |conn| {
        Ok(Nutrition::get_by_range(conn, None)
            .await?
            .iter()
            .map(NutritionItem::from)
            .collect::<Vec<_>>())
    })
    .await
    .inspect(|res| info!("Retrieved {} days of nutrition", res.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_nutrition_list",
            "Error getting the daily nutrition",
        )
    })
}

/// Stores the macronutrients eaten on `date`, in grams, replacing those entered before and prevailing
/// over those of Connect, which come back without any.
pub async fn save_macros(
    pool: &DatabasePool,
    settings: &SettingsLock,
    date: u32,
    protein: Option<u16>,
    carbs: Option<u16>,
    fat: Option<u16>,
) -> Result<(), String> {
    pool.run_in_transaction(async move |tx| {
        Ok(Nutrition::set_macros(tx, date, protein, carbs, fat).await?)
    })
    .await
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_saving_macros",
            "Error saving the macronutrients",
        )
    })?;
    info!("Macronutrients saved succesfully");
    Ok(())
}

/// Inserts a new body composition entry.
pub async fn add_body_composition(
    pool: &DatabasePool,
    settings: &SettingsLock,
    composition: BodyCompositionItem,
) -> Result<(), String> {
    info!("Adding body composition...");

    let res = BodyComposition::insert(
        pool,
        &mut BodyComposition::try_from(&composition).map_err(|e| e.to_string())?,
    )
    .await;

    match res {
        Ok(_) => {
            info!("Body composition added succesfully");
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_adding_body_composition",
            "Error adding the body composition",
        )),
    }
}

/// Deletes the body composition logged on `date`, if any.
pub async fn delete_body_composition(
    pool: &DatabasePool,
    settings: &SettingsLock,
    date: u32,
) -> Result<(), String> {
    let res = BodyComposition::delete_on(pool, date).await;

    let lang = settings_language(settings);
    match res {
        Ok(_) => {
            info!("Body composition deleted succesfully");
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
            "error_deleting_body_composition",
            "Error deleting the body composition",
        )),
    }
}

/// Returns every entry of body measurements, newest first.
pub async fn get_body_measurements(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<BodyMeasurementsItem>, String> {
    info!("Getting body measurements...");

    pool.run_in_connection(async move |conn| {
        Ok(BodyMeasurement::get_by_range(conn, None)
            .await?
            .iter()
            .map(BodyMeasurementsItem::from)
            .collect::<Vec<_>>())
    })
    .await
    .inspect(|res| info!("Retrieved {} entries of body measurements", res.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_body_measurements_list",
            "Error getting the body measurements",
        )
    })
}

/// Stores the body measurements of a day, replacing those it had. Fails without any, or with one out of
/// range.
pub async fn save_body_measurements(
    pool: &DatabasePool,
    settings: &SettingsLock,
    measurements: BodyMeasurementsItem,
) -> Result<(), String> {
    let report = |e: String| {
        report_error(
            e,
            settings,
            "error_saving_body_measurements",
            "Error saving the body measurements",
        )
    };

    let mut measurements = BodyMeasurement::try_from(&measurements).map_err(report)?;
    BodyMeasurement::save(pool, &mut measurements)
        .await
        .map_err(|e| report(e.to_string()))?;
    info!("Body measurements saved succesfully");
    Ok(())
}

/// Deletes the body measurements of `date`, if any.
pub async fn delete_body_measurements(
    pool: &DatabasePool,
    settings: &SettingsLock,
    date: u32,
) -> Result<(), String> {
    BodyMeasurement::delete_on(pool, date).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_deleting_body_measurements",
            "Error deleting the body measurements",
        )
    })?;
    info!("Body measurements deleted succesfully");
    show_notification(NotificationDefinition {
        title: translate("ok_delete_body_entry", settings_language(settings)),
        body: String::new(),
        kind: NotificationKind::Temporal,
    });
    Ok(())
}
