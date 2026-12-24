//! Tells what of a workout can't be loaded with the equipment of its zone, and why.

use std::collections::BTreeMap;

use rusqlite_orm::rusqlite::Connection;
use rustyfit::profile::typedef::Intensity;

use crate::{
    dao::workouts::{
        Workout,
        step::{PercentStep, StepType, WorkoutStep, percent_loads},
    },
    dto::{
        equipment::{LoadedExercise, LoadingIssue, LoadingIssueKind, WorkoutLoadingIssues},
        exercises::ProgressionSuggestion,
    },
    logic::workouts::helpers::{
        plate_notes::{Gym, Gyms, ballast_weight},
        plates::{
            BarKind, Loading, PlateError, gcd, plate_notes, plates_per_bar, sorted_plates,
            stack_weights,
        },
    },
    utils::{strength::round_down, time::now, weight::to_kg},
};

/// What can't be loaded in a workout done at `zone` with those `steps`, in order, nothing without zone.
/// Each issue comes once, with the steps of every superset that has it.
pub(in crate::logic) async fn loading_issues(
    conn: &Connection,
    zone: Option<u16>,
    steps: &[WorkoutStep],
) -> rusqlite_orm::errors::Result<Vec<LoadingIssue>> {
    Ok(Gyms::load(conn).await?.of(zone).issues(steps))
}

/// Like `loading_issues`, for steps not saved: their percentage loads are resolved first, as saving
/// them would.
pub(in crate::logic::workouts) async fn unsaved_loading_issues(
    conn: &Connection,
    zone: Option<u16>,
    mut steps: Vec<WorkoutStep>,
) -> rusqlite_orm::errors::Result<Vec<LoadingIssue>> {
    let gyms = Gyms::load(conn).await?;
    let gym = gyms.of(zone);
    let (mut resolved, percents): (Vec<&mut WorkoutStep>, Vec<PercentStep>) = steps
        .iter_mut()
        .filter(|step| step.kind != StepType::Rest)
        .filter_map(|step| {
            let percent = PercentStep {
                exercise: step.ex_cat.zip(step.ex_id)?,
                zone,
                warmup: step.kind == StepType::Warmup,
                pct: step.one_rm_pct?,
            };
            Some((step, percent))
        })
        .unzip();
    let loads = gym.percent_loads(conn, &percents).await?;
    for (step, load) in resolved.iter_mut().zip(loads) {
        step.weight = load;
    }
    Ok(gym.issues(&steps))
}

/// Loads of the warm-ups of the exercise `category`/`id` at `zone` at each of `pcts` percent of its
/// 1RM, in tenths of a kg, `None` without a 1RM.
pub(in crate::logic::workouts) async fn warmup_loads(
    conn: &Connection,
    category: u16,
    id: u16,
    zone: Option<u16>,
    pcts: &[u8],
) -> rusqlite_orm::errors::Result<Vec<Option<u16>>> {
    let steps: Vec<PercentStep> = pcts
        .iter()
        .map(|&pct| PercentStep {
            exercise: (category, id),
            zone,
            warmup: true,
            pct,
        })
        .collect();
    Gyms::load(conn)
        .await?
        .of(zone)
        .percent_loads(conn, &steps)
        .await
}

/// The enabled workouts with something that can't be loaded, by id.
pub(in crate::logic::workouts) async fn unloadable_workouts(
    conn: &Connection,
) -> rusqlite_orm::errors::Result<Vec<u16>> {
    let gyms = Gyms::load(conn).await?;
    let mut steps = enabled_steps(conn).await?;
    let mut unloadable: Vec<u16> = Workout::get_all(conn)
        .await?
        .into_iter()
        .filter(|workout| {
            steps
                .remove(&workout.id)
                .is_some_and(|steps| gyms.of(workout.zone).has_issues(&steps))
        })
        .map(|workout| workout.id)
        .collect();
    unloadable.sort_unstable();
    Ok(unloadable)
}

/// Steps of each enabled workout, in order.
async fn enabled_steps(
    conn: &Connection,
) -> rusqlite_orm::errors::Result<BTreeMap<u16, Vec<WorkoutStep>>> {
    let mut steps: BTreeMap<u16, Vec<WorkoutStep>> = BTreeMap::new();
    for step in WorkoutStep::get_of_enabled_workouts(conn).await? {
        steps.entry(step.workout).or_default().push(step);
    }
    Ok(steps)
}

/// What the exercise `category`/`id` couldn't load in each enabled workout, by name, with
/// `suggestion` applied, on its own or along with its superset. Workouts without issues are left
/// out.
pub(in crate::logic) async fn suggestion_loading_issues(
    conn: &Connection,
    category: u16,
    id: u16,
    suggestion: &ProgressionSuggestion,
) -> rusqlite_orm::errors::Result<Vec<WorkoutLoadingIssues>> {
    let gyms = Gyms::load(conn).await?;
    let mut steps = enabled_steps(conn).await?;

    let exercise = LoadedExercise {
        ex_cat: category,
        ex_id: id,
    };
    let mut res: Vec<WorkoutLoadingIssues> = Workout::get_all(conn)
        .await?
        .into_iter()
        // Suggestions are only applied to those with progression
        .filter(|workout| workout.progression)
        .filter_map(|workout| {
            let mut steps = steps.remove(&workout.id)?;
            for step in &mut steps {
                apply_weight(step, &exercise, suggestion);
            }
            let mut issues = gyms.of(workout.zone).issues(&steps);
            issues.retain(|issue| issue.exercises.contains(&exercise));
            (!issues.is_empty()).then_some(WorkoutLoadingIssues {
                workout: workout.name,
                issues,
            })
        })
        .collect();
    res.sort_by(|a, b| a.workout.cmp(&b.workout));
    Ok(res)
}

/// Gives the step the suggested weight in the same cases as [`WorkoutStep::apply_progression`].
fn apply_weight(
    step: &mut WorkoutStep,
    exercise: &LoadedExercise,
    suggestion: &ProgressionSuggestion,
) {
    if step.kind != StepType::Exercise
        || step.one_rm_pct.is_some()
        || loaded_exercise(step).as_ref() != Some(exercise)
    {
        return;
    }
    let weight = step.weight.unwrap_or_default();
    let applies = if suggestion.stall {
        weight > suggestion.weight
    } else {
        weight < suggestion.weight
    };
    if applies {
        step.weight = Some(suggestion.weight);
    }
}

impl Gym {
    async fn percent_loads(
        &self,
        conn: &Connection,
        steps: &[PercentStep],
    ) -> rusqlite_orm::errors::Result<Vec<Option<u16>>> {
        percent_loads(conn, steps, now(), |step, one_rm, increment| {
            self.warmup_load(step, one_rm, increment)
        })
        .await
    }

    fn issues(&self, steps: &[WorkoutStep]) -> Vec<LoadingIssue> {
        let mut issues: Vec<LoadingIssue> = Vec::new();
        let found = self
            .supersets(steps)
            .into_iter()
            .flat_map(|superset| self.superset_issues(&superset))
            .chain(
                steps
                    .iter()
                    .filter_map(|step| self.ballast_issue(step).or_else(|| self.band_issue(step))),
            );
        for issue in found {
            match issues.iter_mut().find(|i| i.same_as(&issue)) {
                Some(same) => same.steps.extend(issue.steps),
                None => issues.push(issue),
            }
        }
        for issue in &mut issues {
            issue.steps.sort_unstable();
            issue.steps.dedup();
        }
        issues
    }

    /// Whether `issues` would find any, without looking for the closest weights, the slowest part.
    fn has_issues(&self, steps: &[WorkoutStep]) -> bool {
        self.supersets(steps).into_iter().any(|superset| {
            let loadings = superset.into_iter().map(|(_, loading)| loading).collect();
            self.solve(loadings).is_err()
        }) || steps
            .iter()
            .any(|step| self.ballast_issue(step).is_some() || self.band_issue(step).is_some())
    }

    /// The exercises that can't be loaded even on their own or, if all can, why they can't at once.
    fn superset_issues(&self, superset: &[(&WorkoutStep, Loading)]) -> Vec<LoadingIssue> {
        let loadings: Vec<Loading> = superset.iter().map(|(_, l)| l.clone()).collect();
        let Err(error) = self.solve(loadings) else {
            return Vec::new();
        };

        let alone: Vec<LoadingIssue> = superset
            .iter()
            .filter_map(|(step, loading)| {
                let exercises = vec![loaded_exercise(step)?];
                match self.solve(vec![loading.clone()]).err()? {
                    PlateError::NotEnoughBars => Some(LoadingIssue::of_superset(
                        LoadingIssueKind::Bars,
                        exercises,
                        vec![step.idx],
                    )),
                    PlateError::UnreachableWeight | PlateError::NotEnoughPlates => {
                        let dumbbell = matches!(
                            self.inventory.bars[loading.bar].kind,
                            BarKind::Dumbbell | BarKind::AdjustableDumbbell
                        );
                        Some(LoadingIssue {
                            kind: LoadingIssueKind::Weight,
                            exercises,
                            weight: Some(to_kg(loading.weight)),
                            dumbbells: dumbbell.then_some(loading.bars),
                            nearest: self.nearest_weights(loading),
                            steps: vec![step.idx],
                        })
                    }
                }
            })
            .collect();
        if !alone.is_empty() {
            return alone;
        }

        let mut exercises: Vec<LoadedExercise> = Vec::new();
        for exercise in superset
            .iter()
            .filter_map(|(step, _)| loaded_exercise(step))
        {
            if !exercises.contains(&exercise) {
                exercises.push(exercise);
            }
        }
        let kind = match error {
            PlateError::NotEnoughBars => LoadingIssueKind::Bars,
            PlateError::UnreachableWeight | PlateError::NotEnoughPlates => LoadingIssueKind::Plates,
        };
        let steps = superset.iter().map(|(step, _)| step.idx).collect();
        vec![LoadingIssue::of_superset(kind, exercises, steps)]
    }

    fn solve(&self, superset: Vec<Loading>) -> Result<Vec<String>, PlateError> {
        plate_notes(&self.inventory, &[superset])
            .pop()
            .unwrap_or_else(|| Ok(Vec::new()))
    }

    /// Load of the warm-up `step`, in tenths of a kg, given the 1RM (kg) and the weight increment
    /// (tenths of a kg) of its exercise: the heaviest that can be loaded without going over its
    /// percentage. Without equipment or any so light, it is just rounded down to the increment.
    pub(super) fn warmup_load(&self, step: &PercentStep, one_rm: f32, increment: u16) -> u16 {
        // one_rm * pct / 100 kg, times 10 for tenths
        let most = (one_rm * f32::from(step.pct) / 10.0) as u16;
        if most == 0 {
            return 0;
        }
        self.heaviest_up_to(step.exercise, most)
            .unwrap_or_else(|| round_down(most, increment))
    }

    /// Heaviest load of `exercise` on its own up to `most`, in tenths of a kg. `None` without
    /// equipment or if all it can have is heavier.
    fn heaviest_up_to(&self, exercise: (u16, u16), most: u16) -> Option<u16> {
        let warmup = Intensity::WARMUP;
        let step = WorkoutStep::active(0, 0, warmup, Some(exercise), most, None, None, None);
        let (equipment, exercise) = self.equipment_of(&step)?;
        if equipment.bands {
            return self
                .band_weights()
                .into_iter()
                .rfind(|&w| w > 0 && w <= most);
        }
        if let Some(loading) = self.loading(&step, equipment, exercise.unilateral) {
            return if self.solve(vec![loading.clone()]).is_ok() {
                Some(most)
            } else {
                self.weight_below(&loading)
            };
        }
        let ballast = self.ballasts.get(&equipment.ballast?)?;
        (1..=ballast.count)
            .map(|ingots| ballast_weight(ballast, ingots))
            .rfind(|&w| w <= most)
    }

    /// Closest weights below and above the one of `loading` it could have on its own, in kg.
    fn nearest_weights(&self, loading: &Loading) -> Vec<f32> {
        self.weight_below(loading)
            .into_iter()
            .chain(self.weight_above(loading))
            .map(to_kg)
            .collect()
    }

    /// Closest weight below the one of `loading` it could have on its own.
    fn weight_below(&self, loading: &Loading) -> Option<u16> {
        let bar = &self.inventory.bars[loading.bar];
        if bar.kind == BarKind::AdjustableDumbbell {
            let mut weights = selectable_weights(loading, &bar.weights).into_iter();
            return weights.rfind(|&w| w < loading.weight);
        }
        let (heaviest, loadable) = self.loadable_weights(loading);
        (1..loading.weight.min(heaviest.saturating_add(1)))
            .rev()
            .find(|&w| loadable(w))
    }

    /// Closest weight above the one of `loading` it could have on its own.
    fn weight_above(&self, loading: &Loading) -> Option<u16> {
        let bar = &self.inventory.bars[loading.bar];
        if bar.kind == BarKind::AdjustableDumbbell {
            let mut weights = selectable_weights(loading, &bar.weights).into_iter();
            return weights.find(|&w| w > loading.weight);
        }
        let (heaviest, loadable) = self.loadable_weights(loading);
        (loading.weight.saturating_add(1)..=heaviest).find(|&w| loadable(w))
    }

    /// The heaviest weight `loading` could have at most and whether it could have each one on its
    /// own, without adjustable dumbbells.
    fn loadable_weights(&self, loading: &Loading) -> (u16, impl Fn(u16) -> bool) {
        // Plates only add up to multiples of their common divisor, twice that on a barbell, which
        // takes the same on both sides. Ruling the rest out first spares solving most weights
        let bar = &self.inventory.bars[loading.bar];
        let unit = sorted_plates(&self.inventory.plates)
            .iter()
            .fold(0, |unit, p| gcd(unit, p.weight));
        let step = u32::from(unit) * if bar.kind == BarKind::Barbell { 2 } else { 1 };
        let loadable = move |weight: u16| {
            let loading = Loading {
                weight,
                ..loading.clone()
            };
            let adds_up = plates_per_bar(&loading, bar).is_some_and(|plates| match step {
                0 => plates == 0,
                step => u32::from(plates).is_multiple_of(step),
            });
            adds_up && self.solve(vec![loading]).is_ok()
        };
        // With every plate on, in hundredths of a kg
        let bars = u32::from(self.inventory.bars[loading.bar].weight) * u32::from(loading.bars);
        let plates: u32 = self
            .inventory
            .plates
            .iter()
            .map(|p| u32::from(p.weight) * u32::from(p.count))
            .sum();
        let ballast = loading.ballast.as_ref().map_or(0, |b| u32::from(b.weight));
        let heaviest = u16::try_from((bars + plates + ballast) / 10).unwrap_or(u16::MAX);
        (heaviest, loadable)
    }

    /// The issue of a step loaded just with ballast, if its weight is out of reach.
    fn ballast_issue(&self, step: &WorkoutStep) -> Option<LoadingIssue> {
        let (equipment, _) = self.equipment_of(step)?;
        if equipment.bar.is_some()
            || equipment.plates
            || self.ballast_notes(step, equipment).is_some()
        {
            return None;
        }
        let ballast = self.ballasts.get(&equipment.ballast?)?;
        let weight = step.weight.filter(|&weight| weight > 0)?;

        let weights = || (1..=ballast.count).map(|ingots| ballast_weight(ballast, ingots));
        let below = weights().rfind(|&w| w < weight);
        let above = weights().find(|&w| w > weight);
        Some(LoadingIssue {
            kind: LoadingIssueKind::Weight,
            exercises: vec![loaded_exercise(step)?],
            weight: Some(to_kg(weight)),
            dumbbells: None,
            nearest: below.into_iter().chain(above).map(to_kg).collect(),
            steps: vec![step.idx],
        })
    }
}

impl Gym {
    /// The issue of a step loaded with bands, if no bands add up to its weight.
    fn band_issue(&self, step: &WorkoutStep) -> Option<LoadingIssue> {
        let (equipment, _) = self.equipment_of(step)?;
        if self.band_notes(step, equipment).is_some() || !equipment.bands {
            return None;
        }
        let weight = step.weight.filter(|&weight| weight > 0)?;

        let weights = self.band_weights();
        let below = weights.iter().rfind(|&&w| w < weight);
        let above = weights.iter().find(|&&w| w > weight);
        Some(LoadingIssue {
            kind: LoadingIssueKind::Weight,
            exercises: vec![loaded_exercise(step)?],
            weight: Some(to_kg(weight)),
            dumbbells: None,
            nearest: below.into_iter().chain(above).copied().map(to_kg).collect(),
            steps: vec![step.idx],
        })
    }

    /// Weights an exercise can have with the bands, none included, in tenths of a kg, the lightest
    /// first.
    fn band_weights(&self) -> Vec<u16> {
        stack_weights(&self.bands)
            .into_iter()
            .filter(|w| w.is_multiple_of(10))
            .filter_map(|w| u16::try_from(w / 10).ok())
            .collect()
    }
}

/// Weights `loading` could have by selecting one of `weights`, in hundredths of a kg, the lightest
/// first, on its adjustable dumbbells. Those an exercise can weigh, in tenths of a kg.
fn selectable_weights(loading: &Loading, weights: &[u16]) -> Vec<u16> {
    let ballast = loading.ballast.as_ref().map_or(0, |b| u32::from(b.weight));
    weights
        .iter()
        .map(|&weight| u32::from(weight) * u32::from(loading.bars) + ballast)
        .filter(|total| total.is_multiple_of(10))
        .filter_map(|total| u16::try_from(total / 10).ok())
        .collect()
}

fn loaded_exercise(step: &WorkoutStep) -> Option<LoadedExercise> {
    Some(LoadedExercise {
        ex_cat: step.ex_cat?,
        ex_id: step.ex_id?,
    })
}
