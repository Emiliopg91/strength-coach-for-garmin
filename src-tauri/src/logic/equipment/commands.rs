use rusqlite_orm::database::DatabasePool;
use tauri::State;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dto::equipment::{EquipmentItem, EquipmentUpdate, EquipmentZoneItem, ExerciseLoading},
    logic::equipment,
};

/// The training zones, by name. On failure, shows a persistent error notification and rejects with the
/// message.
#[tauri_rs_ts_ipc::command]
pub async fn get_equipment_zones(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<EquipmentZoneItem>, String> {
    equipment::get_equipment_zones(&pool, &settings).await
}

/// Renames the zone `id`, or adds one with `null`, and returns its id. On failure, or if the name is
/// empty or taken, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_equipment_zone(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    id: Option<u16>,
    name: &str,
) -> Result<u16, String> {
    equipment::save_equipment_zone(&pool, &settings, id, name).await
}

/// Deletes a zone with its equipment and how the exercises are loaded in it, leaving its workouts
/// without zone nor its automatic notes. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_equipment_zone(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    id: u16,
) -> Result<(), String> {
    equipment::delete_equipment_zone(&pool, &settings, &connect, &mtp, id).await
}

/// The equipment of every zone, the heaviest first. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_equipment(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<EquipmentItem>, String> {
    equipment::get_equipment(&pool, &settings).await
}

/// Adds or changes a piece of equipment, and sends again the workouts whose plate notes change. On
/// failure, or if it is not valid, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_equipment(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    equipment: EquipmentUpdate,
) -> Result<(), String> {
    equipment::save_equipment(&pool, &settings, &connect, &mtp, equipment).await
}

/// Deletes a piece of equipment. The exercises using it are left without equipment. On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_equipment(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    id: u16,
) -> Result<(), String> {
    equipment::delete_equipment(&pool, &settings, &connect, &mtp, id).await
}

/// Stores how the exercise `category`/`id` is loaded in `zone`, `null` to leave it without equipment
/// there. On failure, or if it is not valid, shows a persistent error notification and rejects with the
/// message.
#[allow(clippy::too_many_arguments)]
#[tauri_rs_ts_ipc::command]
pub async fn set_exercise_loading(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    category: u16,
    id: u16,
    zone: u16,
    loading: Option<ExerciseLoading>,
) -> Result<(), String> {
    equipment::set_exercise_loading(
        &pool,
        &settings,
        &connect,
        &mtp,
        (category, id),
        zone,
        loading,
    )
    .await
}
