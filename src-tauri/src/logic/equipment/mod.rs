pub mod commands;

use std::collections::HashMap;

use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::info;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        equipment::{Equipment, EquipmentKind},
        equipment_weight::EquipmentWeight,
        exercise_equipment::ExerciseEquipment,
    },
    dto::equipment::{EquipmentItem, EquipmentUpdate, ExerciseLoading},
    logic::{
        report_error,
        workouts::helpers::{plate_notes::refresh_plate_notes, sync::spawn_workout_sync},
    },
};

/// Returns the gym equipment, the heaviest first, with how many exercises use each piece.
pub async fn get_equipment(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<EquipmentItem>, String> {
    pool.run_in_connection(async move |conn| {
        let mut uses: HashMap<u16, u16> = HashMap::new();
        for loading in ExerciseEquipment::get_all(conn).await? {
            for id in [loading.bar, loading.ballast].into_iter().flatten() {
                *uses.entry(id).or_default() += 1;
            }
        }
        let mut weights = EquipmentWeight::get_all(conn).await?;
        Ok(Equipment::get_all(conn)
            .await?
            .into_iter()
            .map(|equipment| {
                let exercises = uses.get(&equipment.id).copied().unwrap_or_default();
                let weights = weights.remove(&equipment.id).unwrap_or_default();
                EquipmentItem::new(equipment, weights, exercises)
            })
            .collect::<Vec<_>>())
    })
    .await
    .inspect(|equipment| info!("Retrieved {} pieces of equipment", equipment.len()))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_equipment_list",
            "Error getting the equipment",
        )
    })
}

/// Adds the equipment, or changes the one with its id.
pub async fn save_equipment(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    equipment: EquipmentUpdate,
) -> Result<(), String> {
    let saved = match validate(&equipment) {
        Ok(()) => store_equipment(pool, equipment).await,
        Err(e) => Err(e.to_string()),
    };
    saved
        .map(|changed| spawn_workout_sync(pool, settings, connect, mtp, changed, true))
        .inspect(|_| info!("Saved equipment"))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_equipment_save",
                "Error saving equipment",
            )
        })
}

fn validate(equipment: &EquipmentUpdate) -> Result<(), &'static str> {
    if equipment.kind == EquipmentKind::AdjustableDumbbell {
        if equipment.weights.is_empty() {
            return Err("The selectable weights are missing");
        }
        if equipment.weights.contains(&0) {
            return Err("The selectable weights must be greater than 0");
        }
    } else if equipment.weight == 0 {
        return Err("The weight must be greater than 0");
    }
    if equipment.count == 0 {
        return Err("The count must be greater than 0");
    }
    if equipment.kind.has_name() && equipment.name.trim().is_empty() {
        return Err("The name is missing");
    }
    Ok(())
}

/// Returns the workouts whose plate notes have changed.
async fn store_equipment(
    pool: &DatabasePool,
    equipment: EquipmentUpdate,
) -> Result<Vec<u16>, String> {
    let stored = pool
        .run_in_transaction(async move |tx| {
            let EquipmentUpdate {
                id,
                kind,
                name,
                mut weight,
                mut weights,
                count,
            } = equipment.clone();
            if kind == EquipmentKind::AdjustableDumbbell {
                weights.sort_unstable();
                weights.dedup();
                weight = weights.last().copied().unwrap_or_default();
            } else {
                weights.clear();
            }
            let name = if kind.has_name() {
                name.trim().to_string()
            } else {
                String::new()
            };
            let Some(id) = id else {
                let mut equipment = Equipment {
                    id: 0,
                    kind,
                    name,
                    weight,
                    count,
                };
                equipment.insert(tx).await?;
                EquipmentWeight::replace(tx, equipment.id, &weights).await?;
                return Ok(Some(refresh_plate_notes(tx, Vec::new()).await?));
            };
            // The exercises using it rely on its kind
            if Equipment::get(tx, id).await?.is_none_or(|e| e.kind != kind) {
                return Ok(None);
            }
            Equipment::update(tx, id, name, weight, count).await?;
            EquipmentWeight::replace(tx, id, &weights).await?;
            Ok(Some(refresh_plate_notes(tx, Vec::new()).await?))
        })
        .await
        .map_err(|e| e.to_string())?;
    stored.ok_or_else(|| "There is no such equipment".to_string())
}

/// Deletes the equipment `id`, along with the loading of the exercises that use it.
pub async fn delete_equipment(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    id: u16,
) -> Result<(), String> {
    pool.run_in_transaction(async move |tx| {
        Equipment::delete(tx, id).await?;
        Ok(refresh_plate_notes(tx, Vec::new()).await?)
    })
    .await
    .map(|changed| spawn_workout_sync(pool, settings, connect, mtp, changed, true))
    .inspect(|_| info!("Deleted equipment {id}"))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_equipment_delete",
            "Error deleting equipment",
        )
    })
}

/// Stores how the exercise is loaded, `None` to leave it without equipment.
pub async fn set_exercise_loading(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    category: u16,
    id: u16,
    loading: Option<ExerciseLoading>,
) -> Result<(), String> {
    let stored = pool
        .run_in_transaction(async move |tx| {
            let Some(loading) = loading.clone() else {
                ExerciseEquipment::delete(tx, category, id).await?;
                return Ok(Some(refresh_plate_notes(tx, Vec::new()).await?));
            };

            let valid = if loading.bands {
                // Bands go alone
                loading.bar.is_none() && loading.ballast.is_none() && !loading.plates
            } else if loading.plates {
                loading.bar.is_none()
            } else {
                loading.bar.is_some() || loading.ballast.is_some()
            };
            if !valid {
                return Ok(None);
            }
            let bar_kind = match loading.bar {
                Some(bar) => match Equipment::get(tx, bar).await? {
                    Some(bar) if bar.kind.is_bar() => Some(bar.kind),
                    _ => return Ok(None),
                },
                None => None,
            };
            if let Some(dumbbells) = loading.dumbbells
                && (!bar_kind.is_some_and(|kind| kind.is_dumbbell()) || !matches!(dumbbells, 1 | 2))
            {
                return Ok(None);
            }
            if let Some(ballast) = loading.ballast
                && Equipment::get(tx, ballast)
                    .await?
                    .is_none_or(|e| e.kind != EquipmentKind::Ballast)
            {
                return Ok(None);
            }

            let mut equipment = ExerciseEquipment {
                ex_cat: category,
                ex_id: id,
                bar: loading.bar,
                ballast: loading.ballast,
                dumbbells: loading.dumbbells,
                bands: loading.bands,
                plates: loading.plates,
            };
            equipment.save(tx).await?;
            Ok(Some(refresh_plate_notes(tx, Vec::new()).await?))
        })
        .await
        .map_err(|e| e.to_string());

    stored
        .and_then(|changed| {
            changed.ok_or_else(|| "The equipment can't load an exercise".to_string())
        })
        .map(|changed| spawn_workout_sync(pool, settings, connect, mtp, changed, true))
        .inspect(|_| info!("Updated the loading of exercise {category} - {id}"))
        .map_err(|e| {
            report_error(
                e,
                settings,
                "error_updating_exercise",
                "Error updating the loading of the exercise",
            )
        })
}
