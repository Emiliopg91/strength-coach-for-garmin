//! Generates the notes of the workout steps that tell how to load them, from the gym equipment and
//! the one each exercise uses.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use rusqlite_orm::rusqlite::{Connection, Transaction};

use crate::{
    dao::{
        equipment::{Equipment, EquipmentKind},
        exercise::Exercise,
        exercise_equipment::ExerciseEquipment,
        workout::Workout,
        workout_device::WorkoutDevice,
        workout_step::{StepType, WorkoutStep},
    },
    logic::workouts::helpers::{
        loading_issues::loading_issues,
        plates::{
            Ballast, Bar, BarKind, Inventory, Loading, Plate, plate_notes, sorted_plates,
            stack_notes,
        },
    },
    utils::time::now,
};

/// Longest notes a step can store.
const MAX_NOTES: usize = 200;

/// Resolves the percentage loads of `exercises` and then generates the plate notes, as they depend on
/// the loads. Returns the workouts changed by either, already queued for their devices and for
/// Connect.
pub(crate) async fn refresh_loads(
    tx: &Transaction<'_>,
    exercises: &HashSet<(u16, u16)>,
) -> rusqlite_orm::errors::Result<Vec<u16>> {
    let refreshed = WorkoutStep::refresh_percent_loads(tx, Some(exercises), now()).await?;
    refresh_plate_notes(tx, refreshed).await
}

/// Generates the notes of the steps of the enabled workouts whose exercise has equipment and
/// automatic notes, clearing them if it can't be loaded. Returns `workouts`, those the caller already
/// changed, along with the ones whose notes have changed, which are queued for their devices and for
/// Connect.
pub(crate) async fn refresh_plate_notes(
    tx: &Transaction<'_>,
    workouts: Vec<u16>,
) -> rusqlite_orm::errors::Result<Vec<u16>> {
    let steps = WorkoutStep::get_of_enabled_workouts(tx).await?;
    let changed = write_plate_notes(tx, steps).await?;
    let workouts: BTreeSet<u16> = workouts.into_iter().chain(changed).collect();
    Ok(workouts.into_iter().collect())
}

/// Like `refresh_plate_notes`, for `workout` alone and even if it's disabled. Returns whether its
/// notes have changed and whether something in it can't be loaded.
pub(in crate::logic::workouts) async fn refresh_workout_plate_notes(
    tx: &Transaction<'_>,
    workout: u16,
) -> rusqlite_orm::errors::Result<(bool, bool)> {
    let Some(workout) = Workout::get_with_steps(tx, workout).await? else {
        return Ok((false, false));
    };
    let issues = loading_issues(tx, &workout.steps).await?;
    let changed = write_plate_notes(tx, workout.steps).await?;
    Ok((!changed.is_empty(), !issues.is_empty()))
}

/// Generates and stores the notes of `steps`, with every step of their workouts in order. Returns
/// the workouts whose notes have changed, once queued.
async fn write_plate_notes(
    tx: &Transaction<'_>,
    steps: Vec<WorkoutStep>,
) -> rusqlite_orm::errors::Result<Vec<u16>> {
    let gym = Gym::load(tx).await?;
    let mut by_workout: BTreeMap<u16, Vec<WorkoutStep>> = BTreeMap::new();
    for step in steps {
        by_workout.entry(step.workout).or_default().push(step);
    }

    let mut changed = Vec::new();
    for (workout, steps) in by_workout {
        let mut any = false;
        for (step, notes) in gym.notes(&steps) {
            if step.notes.as_deref().unwrap_or_default() != notes.as_deref().unwrap_or_default() {
                WorkoutStep::set_notes(tx, workout, step.idx, notes).await?;
                any = true;
            }
        }
        if any {
            changed.push(workout);
        }
    }
    WorkoutDevice::requeue_on_devices(tx, &changed).await?;
    // Also those never uploaded to Connect, which have no entry for it yet
    WorkoutDevice::set_connect_pending(tx, &changed, true).await?;
    Ok(changed)
}

/// Equipment of the gym and how the exercises use it.
pub(super) struct Gym {
    pub(super) inventory: Inventory,
    /// Position in the inventory of each bar, by id
    bars: HashMap<u16, usize>,
    /// Position in the inventory of the plates held without a bar
    plates: usize,
    pub(super) ballasts: HashMap<u16, Equipment>,
    /// Bands, the strongest first, one entry per resistance
    pub(super) bands: Vec<Plate>,
    loadings: HashMap<(u16, u16), ExerciseEquipment>,
    exercises: HashMap<(u16, u16), Exercise>,
}

impl Gym {
    pub(super) async fn load(conn: &Connection) -> rusqlite_orm::errors::Result<Self> {
        let loadings: HashMap<(u16, u16), ExerciseEquipment> = ExerciseEquipment::get_all(conn)
            .await?
            .into_iter()
            .map(|l| ((l.ex_cat, l.ex_id), l))
            .collect();
        let exercises = Exercise::get_by_keys(conn, loadings.keys())
            .await?
            .into_iter()
            .map(|e| ((e.category, e.id), e))
            .collect();
        Ok(Self::new(
            Equipment::get_all(conn).await?,
            loadings,
            exercises,
        ))
    }

    fn new(
        equipment: Vec<Equipment>,
        loadings: HashMap<(u16, u16), ExerciseEquipment>,
        exercises: HashMap<(u16, u16), Exercise>,
    ) -> Self {
        let mut gym = Self {
            inventory: Inventory {
                bars: Vec::new(),
                plates: Vec::new(),
            },
            bars: HashMap::new(),
            plates: 0,
            ballasts: HashMap::new(),
            bands: Vec::new(),
            loadings,
            exercises,
        };
        for item in equipment {
            let kind = match item.kind {
                EquipmentKind::Barbell => BarKind::Barbell,
                EquipmentKind::Dumbbell => BarKind::Dumbbell,
                EquipmentKind::Plate => {
                    gym.inventory.plates.push(Plate {
                        weight: item.weight,
                        count: item.count,
                    });
                    continue;
                }
                EquipmentKind::Ballast => {
                    gym.ballasts.insert(item.id, item);
                    continue;
                }
                EquipmentKind::Band => {
                    gym.bands.push(Plate {
                        weight: item.weight,
                        count: item.count,
                    });
                    continue;
                }
            };
            gym.bars.insert(item.id, gym.inventory.bars.len());
            gym.inventory.bars.push(Bar {
                kind,
                weight: item.weight,
                count: item.count,
            });
        }
        gym.bands = sorted_plates(&gym.bands);
        gym.plates = gym.inventory.bars.len();
        gym.inventory.bars.push(Bar {
            kind: BarKind::Plates,
            weight: 0,
            count: u8::MAX,
        });
        gym
    }

    /// Notes of the steps of a workout, in order, that have them generated, `None` for those that
    /// can't be loaded.
    fn notes<'a>(&self, steps: &'a [WorkoutStep]) -> Vec<(&'a WorkoutStep, Option<String>)> {
        let mut notes: BTreeMap<u16, (&WorkoutStep, Option<String>)> = steps
            .iter()
            .filter_map(|step| {
                let (equipment, exercise) = self.equipment_of(step)?;
                exercise.auto_notes.then(|| {
                    let notes = self
                        .ballast_notes(step, equipment)
                        .or_else(|| self.band_notes(step, equipment));
                    (step.idx, (step, notes))
                })
            })
            .collect();

        // Even those without automatic notes, as their plates aren't free for the rest
        let supersets = self.supersets(steps);
        let loadings: Vec<Vec<Loading>> = supersets
            .iter()
            .map(|superset| superset.iter().map(|(_, l)| l.clone()).collect())
            .collect();
        for (superset, solved) in supersets
            .iter()
            .zip(plate_notes(&self.inventory, &loadings))
        {
            // One that can't be loaded leaves the whole superset without notes
            for ((step, _), text) in superset.iter().zip(solved.unwrap_or_default()) {
                if let Some((_, notes)) = notes.get_mut(&step.idx) {
                    *notes = Some(text).filter(|text| text.chars().count() <= MAX_NOTES);
                }
            }
        }
        notes.into_values().collect()
    }

    /// Steps of each superset that load a bar or plates without one, with how they do it.
    pub(super) fn supersets<'a>(
        &self,
        steps: &'a [WorkoutStep],
    ) -> Vec<Vec<(&'a WorkoutStep, Loading)>> {
        supersets_of(steps)
            .into_iter()
            .map(|superset| {
                superset
                    .into_iter()
                    .filter_map(|step| {
                        let (equipment, exercise) = self.equipment_of(step)?;
                        Some((step, self.loading(step, equipment, exercise.unilateral)?))
                    })
                    .collect()
            })
            .collect()
    }

    /// Equipment of the exercise of the step, `None` if it has none.
    pub(super) fn equipment_of(
        &self,
        step: &WorkoutStep,
    ) -> Option<(&ExerciseEquipment, &Exercise)> {
        if matches!(step.kind, StepType::Rest | StepType::Repeat) {
            return None;
        }
        let key = step.ex_cat.zip(step.ex_id)?;
        self.loadings.get(&key).zip(self.exercises.get(&key))
    }

    /// How the step loads its bar or plates, `None` if it has neither or no weight.
    fn loading(
        &self,
        step: &WorkoutStep,
        equipment: &ExerciseEquipment,
        unilateral: bool,
    ) -> Option<Loading> {
        let bar = if equipment.plates {
            self.plates
        } else {
            *self.bars.get(&equipment.bar?)?
        };
        let bars = match self.inventory.bars[bar].kind {
            BarKind::Barbell | BarKind::Plates => 1,
            BarKind::Dumbbell => equipment
                .dumbbells
                .unwrap_or(if unilateral { 1 } else { 2 }),
        };
        let ballast = equipment
            .ballast
            .and_then(|id| self.ballasts.get(&id))
            .map(|ballast| Ballast {
                name: ballast.name.clone(),
                weight: ballast_weight(ballast, ballast.count).saturating_mul(10),
            });
        Some(Loading {
            weight: step.weight.filter(|&weight| weight > 0)?,
            bar,
            bars,
            ballast,
        })
    }

    /// Notes of a step loaded just with ballast: the ingots closest to its weight, not told when it
    /// is worn full. `None` if it has a bar or plates, no weight or one out of reach.
    pub(super) fn ballast_notes(
        &self,
        step: &WorkoutStep,
        equipment: &ExerciseEquipment,
    ) -> Option<String> {
        if equipment.bar.is_some() || equipment.plates {
            return None;
        }
        let ballast = self.ballasts.get(&equipment.ballast?)?;
        let weight = step.weight.filter(|&weight| weight > 0)?;

        let off = |ingots: u8| ballast_weight(ballast, ingots).abs_diff(weight);
        let ingots = (1..=ballast.count).min_by_key(|&ingots| off(ingots))?;
        // Over half an ingot, in hundredths of a kg
        if u32::from(off(ingots)) * 20 > u32::from(ballast.weight) {
            return None;
        }
        Some(if ingots == ballast.count {
            ballast.name.clone()
        } else {
            format!("{} {ingots}", ballast.name)
        })
    }
}

impl Gym {
    /// Notes of a step loaded with bands: the fewest that add up to its weight. `None` if it isn't
    /// loaded with them, has no weight or no bands add up to it.
    pub(super) fn band_notes(
        &self,
        step: &WorkoutStep,
        equipment: &ExerciseEquipment,
    ) -> Option<String> {
        if !equipment.bands {
            return None;
        }
        let weight = step.weight.filter(|&weight| weight > 0)?;
        stack_notes(weight.checked_mul(10)?, &self.bands)
    }
}

/// Weight of that many ingots, in tenths of a kg as the one of the exercises, rounded down.
pub(super) fn ballast_weight(ballast: &Equipment, ingots: u8) -> u16 {
    let weight = u32::from(ballast.weight) * u32::from(ingots) / 10;
    u16::try_from(weight).unwrap_or(u16::MAX)
}

/// The exercise steps done in turns without time to reload, in order: those in the same innermost
/// loop, or each on its own out of any.
fn supersets_of(steps: &[WorkoutStep]) -> Vec<Vec<&WorkoutStep>> {
    let loops: Vec<(u16, u16)> = steps
        .iter()
        .filter(|s| s.kind == StepType::Repeat)
        .filter_map(|s| Some((s.begin_idx?, s.idx)))
        .collect();

    let mut supersets: Vec<Vec<&WorkoutStep>> = Vec::new();
    // Position of the superset of each loop
    let mut by_loop: HashMap<(u16, u16), usize> = HashMap::new();
    for step in steps {
        if matches!(step.kind, StepType::Rest | StepType::Repeat) {
            continue;
        }
        let within = loops
            .iter()
            .filter(|(begin, end)| (*begin..*end).contains(&step.idx))
            .min_by_key(|(begin, end)| end - begin);
        let superset = match within {
            Some(&within) => *by_loop.entry(within).or_insert(supersets.len()),
            None => supersets.len(),
        };
        if superset == supersets.len() {
            supersets.push(Vec::new());
        }
        supersets[superset].push(step);
    }
    supersets
}
