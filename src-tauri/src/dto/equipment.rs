use crate::dao::{
    equipment::{Equipment, EquipmentKind, zone::EquipmentZone},
    exercises::equipment::ExerciseEquipment,
};

/// A place to train at, with its own equipment.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentZoneItem {
    pub id: u16,
    pub name: String,
}

impl From<EquipmentZone> for EquipmentZoneItem {
    fn from(value: EquipmentZone) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItem {
    pub id: u16,
    pub zone: u16,
    pub kind: EquipmentKind,
    /// Empty for plates and bands
    pub name: String,
    /// In hundredths of a kg; crosses the IPC in kg. Of each ingot for ballast, the resistance for
    /// bands, the heaviest selectable one for adjustable dumbbells
    #[serde(with = "crate::utils::weight::kg_hundredths")]
    pub weight: u16,
    /// Those that can be selected on adjustable dumbbells, the lightest first, in hundredths of a kg;
    /// cross the IPC in kg. Empty for the rest
    #[serde(with = "crate::utils::weight::kg_hundredths_list")]
    pub weights: Vec<u16>,
    /// Units, not pairs. Ingots for ballast
    pub count: u8,
    /// Exercises using it
    pub exercises: u16,
}

impl EquipmentItem {
    pub fn new(equipment: Equipment, weights: Vec<u16>, exercises: u16) -> Self {
        Self {
            id: equipment.id,
            zone: equipment.zone,
            kind: equipment.kind,
            name: equipment.name,
            weight: equipment.weight,
            weights,
            count: equipment.count,
            exercises,
        }
    }
}

/// Equipment to add or change.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentUpdate {
    /// `None` to add it
    pub id: Option<u16>,
    /// The one it is added to. Must be the one it has when changing it
    pub zone: u16,
    /// Must be the one it has when changing it
    pub kind: EquipmentKind,
    /// Ignored for plates and bands
    pub name: String,
    /// In hundredths of a kg; crosses the IPC in kg. Of each ingot for ballast, the resistance for
    /// bands. Ignored for adjustable dumbbells
    #[serde(with = "crate::utils::weight::kg_hundredths")]
    pub weight: u16,
    /// Those that can be selected on adjustable dumbbells, in any order, in hundredths of a kg; cross
    /// the IPC in kg. Ignored for the rest
    #[serde(with = "crate::utils::weight::kg_hundredths_list")]
    pub weights: Vec<u16>,
    /// Units, not pairs. Ingots for ballast
    pub count: u8,
}

/// How an exercise is loaded: with a bar or plates without one, ballast, or with bands alone.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone, PartialEq)]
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
    /// With the bands that add up to its weight, without bar nor ballast
    pub bands: bool,
    /// With the plates that add up to its weight, held without a bar. Ballast may go along
    pub plates: bool,
}

/// How an exercise is loaded in a zone.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ZoneLoading {
    pub zone: u16,
    pub loading: ExerciseLoading,
}

impl From<ExerciseEquipment> for ZoneLoading {
    fn from(value: ExerciseEquipment) -> Self {
        Self {
            zone: value.zone,
            loading: value.into(),
        }
    }
}

impl From<ExerciseEquipment> for ExerciseLoading {
    fn from(value: ExerciseEquipment) -> Self {
        Self {
            bar: value.bar,
            ballast: value.ballast,
            dumbbells: value.dumbbells,
            bands: value.bands,
            plates: value.plates,
        }
    }
}

#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LoadingIssueKind {
    /// The exercise can't be loaded at its weight
    Weight,
    /// There are fewer bars than needed at once
    Bars,
    /// The exercises can be loaded one by one, but there aren't plates for all at once
    Plates,
}

#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LoadedExercise {
    pub ex_cat: u16,
    pub ex_id: u16,
}

/// Why some exercises of a workout can't be loaded with the gym equipment.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LoadingIssue {
    pub kind: LoadingIssueKind,
    /// The one with that weight, or those of the superset
    pub exercises: Vec<LoadedExercise>,
    /// In kg, only for the issues with the weight
    pub weight: Option<f32>,
    /// Dumbbells sharing that weight, `None` if it isn't loaded on them
    pub dumbbells: Option<u8>,
    /// Closest weights that can be loaded, below and above, in kg
    pub nearest: Vec<f32>,
    /// Positions of the workout steps that have it, in order: those of the exercise, or every
    /// exercise of the supersets
    pub steps: Vec<u16>,
}

/// What can't be loaded in a workout.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutLoadingIssues {
    pub workout: String,
    pub issues: Vec<LoadingIssue>,
}

impl LoadingIssue {
    pub fn of_superset(
        kind: LoadingIssueKind,
        exercises: Vec<LoadedExercise>,
        steps: Vec<u16>,
    ) -> Self {
        Self {
            kind,
            exercises,
            weight: None,
            dumbbells: None,
            nearest: Vec::new(),
            steps,
        }
    }

    /// Whether it is the same issue as `other`, wherever each is.
    pub fn same_as(&self, other: &Self) -> bool {
        (
            &self.kind,
            &self.exercises,
            self.weight,
            self.dumbbells,
            &self.nearest,
        ) == (
            &other.kind,
            &other.exercises,
            other.weight,
            other.dumbbells,
            &other.nearest,
        )
    }
}
