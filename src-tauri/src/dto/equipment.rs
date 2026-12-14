use serde::{Deserialize, Serialize};

use crate::dao::{
    equipment::{Equipment, EquipmentKind},
    exercise_equipment::ExerciseEquipment,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItem {
    pub id: u16,
    pub kind: EquipmentKind,
    /// Empty for plates
    pub name: String,
    /// In hundredths of a kg; crosses the IPC in kg. Of each ingot for ballast
    #[serde(with = "crate::utils::weight::kg_hundredths")]
    pub weight: u16,
    /// Units, not pairs. Ingots for ballast
    pub count: u8,
    /// Exercises using it
    pub exercises: u16,
}

impl EquipmentItem {
    pub fn new(equipment: Equipment, exercises: u16) -> Self {
        Self {
            id: equipment.id,
            kind: equipment.kind,
            name: equipment.name,
            weight: equipment.weight,
            count: equipment.count,
            exercises,
        }
    }
}

/// Equipment to add or change.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentUpdate {
    /// `None` to add it
    pub id: Option<u16>,
    /// Must be the one it has when changing it
    pub kind: EquipmentKind,
    /// Ignored for plates
    pub name: String,
    /// In hundredths of a kg; crosses the IPC in kg. Of each ingot for ballast
    #[serde(with = "crate::utils::weight::kg_hundredths")]
    pub weight: u16,
    /// Units, not pairs. Ingots for ballast
    pub count: u8,
}

/// How an exercise is loaded: with a bar, ballast or both.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseLoading {
    /// Id of the barbell or dumbbell
    pub bar: Option<u16>,
    /// Id of the ballast worn, whose weight counts in the one of the exercise. Along with a bar it
    /// is worn full; on its own, with the ingots that add up to the weight
    pub ballast: Option<u16>,
    /// Dumbbells held at once, 1 or 2, sharing the weight of the exercise. `None` if its bar isn't a
    /// dumbbell, or for the usual ones: one if the exercise is unilateral, else two
    pub dumbbells: Option<u8>,
}

impl From<ExerciseEquipment> for ExerciseLoading {
    fn from(value: ExerciseEquipment) -> Self {
        Self {
            bar: value.bar,
            ballast: value.ballast,
            dumbbells: value.dumbbells,
        }
    }
}
