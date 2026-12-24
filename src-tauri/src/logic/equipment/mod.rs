pub mod commands;

use std::collections::HashMap;

use rusqlite_orm::{database::DatabasePool, errors::DatabaseError};
use tauri_plugin_log::log::info;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        equipment::{Equipment, EquipmentKind, weight::EquipmentWeight, zone::EquipmentZone},
        exercises::equipment::ExerciseEquipment,
    },
    dto::equipment::{EquipmentItem, EquipmentUpdate, EquipmentZoneItem, ExerciseLoading},
    logic::{
        report_error,
        workouts::helpers::{
            plate_notes::{clear_zone_notes, refresh_loads},
            sync::spawn_workout_sync,
        },
    },
};

/// Returns the training zones, by name.
pub async fn get_equipment_zones(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<EquipmentZoneItem>, String> {
    pool.run_in_connection(async |conn| {
        Ok(EquipmentZone::get_all(conn)
            .await?
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>())
    })
    .await
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_equipment_list",
            "Error getting the training zones",
        )
    })
}

/// Renames the zone `id`, or adds one with `None`. Returns its id.
pub async fn save_equipment_zone(
    pool: &DatabasePool,
    settings: &SettingsLock,
    id: Option<u16>,
    name: &str,
) -> Result<u16, String> {
    store_zone(pool, id, name.trim().to_string())
        .await
        .inspect(|id| info!("Saved training zone {id}"))
        .map_err(|e| report_error(e, settings, "error_zone_save", "Error saving training zone"))
}

async fn store_zone(pool: &DatabasePool, id: Option<u16>, name: String) -> Result<u16, String> {
    let zones: Vec<EquipmentZone> = pool
        .run_in_connection(async |conn| Ok(EquipmentZone::get_all(conn).await?))
        .await
        .map_err(|e: DatabaseError| e.to_string())?;
    check_zone(&zones, id, &name)?;
    pool.run_in_transaction(async move |tx| {
        if let Some(id) = id {
            EquipmentZone::rename(tx, id, name.clone()).await?;
            return Ok(id);
        }
        let mut zone = EquipmentZone {
            id: 0,
            name: name.clone(),
        };
        zone.insert(tx).await?;
        Ok(zone.id)
    })
    .await
    .map_err(|e: DatabaseError| e.to_string())
}

/// Checks that the zone `id`, or a new one with `None`, can be called `name` among `zones`.
fn check_zone(zones: &[EquipmentZone], id: Option<u16>, name: &str) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("The name is missing");
    }
    if id.is_some_and(|id| zones.iter().all(|zone| zone.id != id)) {
        return Err("There is no such zone");
    }
    let taken = zones
        .iter()
        .any(|zone| Some(zone.id) != id && zone.name.to_lowercase() == name.to_lowercase());
    if taken {
        return Err("There is another zone with that name");
    }
    Ok(())
}

/// Deletes the zone `id` with its equipment and how the exercises are loaded in it. Its workouts are
/// left without zone nor the notes generated for it.
pub async fn delete_equipment_zone(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    id: u16,
) -> Result<(), String> {
    pool.run_in_transaction(async move |tx| {
        // While its equipment still tells which notes are generated
        let mut changed = clear_zone_notes(tx, id).await?;
        EquipmentZone::delete(tx, id).await?;
        changed.extend(refresh_loads(tx, None).await?);
        changed.sort_unstable();
        changed.dedup();
        Ok(changed)
    })
    .await
    .map(|changed| spawn_workout_sync(pool, settings, connect, mtp, changed, true))
    .inspect(|_| info!("Deleted training zone {id}"))
    .map_err(|e| {
        report_error(
            e,
            settings,
            "error_zone_delete",
            "Error deleting training zone",
        )
    })
}

/// Returns the equipment of every zone, the heaviest first, with how many exercises use each piece.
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

/// Checks the values of `equipment` before storing it.
pub(crate) fn validate(equipment: &EquipmentUpdate) -> Result<(), &'static str> {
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

/// Returns the workouts whose loads or plate notes have changed.
async fn store_equipment(
    pool: &DatabasePool,
    equipment: EquipmentUpdate,
) -> Result<Vec<u16>, String> {
    let stored = pool
        .run_in_transaction(async move |tx| {
            let EquipmentUpdate {
                id,
                zone,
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
                    zone,
                    kind,
                    name,
                    weight,
                    count,
                };
                equipment.insert(tx).await?;
                EquipmentWeight::replace(tx, equipment.id, &weights).await?;
                return Ok(Some(refresh_loads(tx, None).await?));
            };
            // The exercises using it rely on its zone and kind
            if Equipment::get(tx, id)
                .await?
                .is_none_or(|e| e.kind != kind || e.zone != zone)
            {
                return Ok(None);
            }
            Equipment::update(tx, id, name, weight, count).await?;
            EquipmentWeight::replace(tx, id, &weights).await?;
            Ok(Some(refresh_loads(tx, None).await?))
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
        Ok(refresh_loads(tx, None).await?)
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

/// Checks that `loading` can load an exercise, given the kinds of its bar and ballast, `None` for
/// those it hasn't or that don't exist.
pub(crate) fn check_loading(
    loading: &ExerciseLoading,
    bar: Option<EquipmentKind>,
    ballast: Option<EquipmentKind>,
) -> Result<(), &'static str> {
    if loading.bands {
        if loading.bar.is_some() || loading.ballast.is_some() || loading.plates {
            return Err("Bands go alone, without bar, ballast nor plates");
        }
    } else if loading.plates {
        if loading.bar.is_some() {
            return Err("Plates without a bar can't have a bar");
        }
    } else if loading.bar.is_none() && loading.ballast.is_none() {
        return Err("It needs a bar, ballast, plates or bands");
    }
    if loading.bar.is_some() && !bar.is_some_and(|kind| kind.is_bar()) {
        return Err("The bar must be a barbell or a dumbbell");
    }
    if let Some(dumbbells) = loading.dumbbells
        && (!bar.is_some_and(|kind| kind.is_dumbbell()) || !matches!(dumbbells, 1 | 2))
    {
        return Err("Dumbbells, 1 or 2, go only with a dumbbell as the bar");
    }
    if loading.ballast.is_some() && ballast != Some(EquipmentKind::Ballast) {
        return Err("The ballast must be ballast equipment");
    }
    Ok(())
}

/// Stores how the exercise is loaded in `zone`, `None` to leave it without equipment.
pub async fn set_exercise_loading(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    (category, id): (u16, u16),
    zone: u16,
    loading: Option<ExerciseLoading>,
) -> Result<(), String> {
    let stored = pool
        .run_in_transaction(async move |tx| {
            let Some(loading) = loading.clone() else {
                ExerciseEquipment::delete(tx, category, id, zone).await?;
                return Ok(Some(refresh_loads(tx, None).await?));
            };

            // Only the equipment of the zone counts
            let kind_of = async |id: Option<u16>| -> rusqlite_orm::errors::Result<_> {
                Ok(match id {
                    Some(id) => Equipment::get(tx, id)
                        .await?
                        .filter(|e| e.zone == zone)
                        .map(|e| e.kind),
                    None => None,
                })
            };
            let bar = kind_of(loading.bar).await?;
            let ballast = kind_of(loading.ballast).await?;
            if EquipmentZone::get(tx, zone).await?.is_none() {
                return Ok(None);
            }
            if check_loading(&loading, bar, ballast).is_err() {
                return Ok(None);
            }

            let mut equipment = ExerciseEquipment {
                ex_cat: category,
                ex_id: id,
                zone,
                bar: loading.bar,
                ballast: loading.ballast,
                dumbbells: loading.dumbbells,
                bands: loading.bands,
                plates: loading.plates,
            };
            equipment.save(tx).await?;
            Ok(Some(refresh_loads(tx, None).await?))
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
