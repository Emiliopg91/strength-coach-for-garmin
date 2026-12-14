use rusqlite_orm::database::DatabasePool;
use strength_coach_for_garmin_macros::traced_command;
use tauri::State;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dto::equipment::{EquipmentItem, EquipmentUpdate, ExerciseLoading},
    logic::equipment,
};

/// The gym equipment, the heaviest first. On failure, shows a persistent error notification and
/// rejects with the message.
#[traced_command]
#[tauri::command]
pub async fn get_equipment(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<EquipmentItem>, String> {
    equipment::get_equipment(&pool, &settings).await
}

/// Adds or changes a piece of equipment, and sends again the workouts whose plate notes change. On
/// failure, or if it is not valid, shows a persistent error notification and rejects with the message.
#[traced_command]
#[tauri::command]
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
#[traced_command]
#[tauri::command]
pub async fn delete_equipment(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    id: u16,
) -> Result<(), String> {
    equipment::delete_equipment(&pool, &settings, &connect, &mtp, id).await
}

/// Stores how the exercise `category`/`id` is loaded, `null` to leave it without equipment. On
/// failure, or if it is not valid, shows a persistent error notification and rejects with the
/// message.
#[traced_command]
#[tauri::command]
pub async fn set_exercise_loading(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    category: u16,
    id: u16,
    loading: Option<ExerciseLoading>,
) -> Result<(), String> {
    equipment::set_exercise_loading(&pool, &settings, &connect, &mtp, category, id, loading).await
}
