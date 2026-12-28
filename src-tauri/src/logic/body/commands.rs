use rusqlite_orm::database::DatabasePool;
use tauri::State;

use crate::{
    SettingsLock,
    dto::body::{BodyCompositionItem, BodyMeasurementsItem, HealthItem, NutritionItem},
    logic::body,
};

/// Every body composition entry, newest first. On failure, shows a persistent error notification
/// and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_body_composition(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<BodyCompositionItem>, String> {
    body::get_body_composition(&pool, &settings).await
}

/// The daily health metrics downloaded from Garmin Connect, newest first. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_health(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<HealthItem>, String> {
    body::get_health(&pool, &settings).await
}

/// The calories and macronutrients of the days with any data, newest first: those entered by the user
/// over those downloaded from Garmin Connect. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_nutrition(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<NutritionItem>, String> {
    body::get_nutrition(&pool, &settings).await
}

/// Stores the macronutrients eaten on `date` (Unix seconds), in grams, replacing those entered
/// before and prevailing over those of Garmin Connect; without any, those of Connect come back. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_macros(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    date: u32,
    protein: Option<u16>,
    carbs: Option<u16>,
    fat: Option<u16>,
) -> Result<(), String> {
    body::save_macros(&pool, &settings, date, protein, carbs, fat).await
}

/// Stores a new body composition entry. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn add_body_composition(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    composition: BodyCompositionItem,
) -> Result<(), String> {
    body::add_body_composition(&pool, &settings, composition).await
}

/// Deletes the body composition logged at `date` (Unix seconds), notifying on success. On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_body_composition(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    date: u32,
) -> Result<(), String> {
    body::delete_body_composition(&pool, &settings, date).await
}

/// Every entry of body measurements, newest first. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_body_measurements(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<BodyMeasurementsItem>, String> {
    body::get_body_measurements(&pool, &settings).await
}

/// Stores the body measurements of a day, replacing those it had. On failure, as without any measurement, shows
/// a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_body_measurements(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    measurements: BodyMeasurementsItem,
) -> Result<(), String> {
    body::save_body_measurements(&pool, &settings, measurements).await
}

/// Deletes the body measurements of `date` (Unix seconds), notifying on success. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_body_measurements(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    date: u32,
) -> Result<(), String> {
    body::delete_body_measurements(&pool, &settings, date).await
}
