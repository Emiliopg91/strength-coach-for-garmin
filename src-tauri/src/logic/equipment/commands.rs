use rusqlite_orm::database::DatabasePool;
use strength_coach_for_garmin_macros::traced_command;
use tauri::State;

use crate::{
    SettingsLock,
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

/// Adds or changes a piece of equipment. On failure, or if it is not valid, shows a persistent error
/// notification and rejects with the message.
#[traced_command]
#[tauri::command]
pub async fn save_equipment(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    equipment: EquipmentUpdate,
) -> Result<(), String> {
    equipment::save_equipment(&pool, &settings, equipment).await
}

/// Deletes a piece of equipment. The exercises loaded on it are left without equipment, and those
/// using it as ballast without it. On failure, shows a persistent error notification and rejects
/// with the message.
#[traced_command]
#[tauri::command]
pub async fn delete_equipment(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    id: u16,
) -> Result<(), String> {
    equipment::delete_equipment(&pool, &settings, id).await
}

/// Stores how the exercise `category`/`id` is loaded, `null` to leave it without equipment. On
/// failure, or if it is not valid, shows a persistent error notification and rejects with the
/// message.
#[traced_command]
#[tauri::command]
pub async fn set_exercise_loading(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    category: u16,
    id: u16,
    loading: Option<ExerciseLoading>,
) -> Result<(), String> {
    equipment::set_exercise_loading(&pool, &settings, category, id, loading).await
}
