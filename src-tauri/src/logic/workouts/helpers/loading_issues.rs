//! Tells what of a workout can't be loaded with the gym equipment, and why.

use std::collections::BTreeMap;

use rusqlite_orm::rusqlite::Connection;

use crate::{
    dao::{
        workout::Workout,
        workout_step::{StepType, WorkoutStep},
    },
    dto::{
        equipment::{LoadedExercise, LoadingIssue, LoadingIssueKind, WorkoutLoadingIssues},
        exercises::ProgressionSuggestion,
    },
    logic::workouts::helpers::{
        plate_notes::{Gym, ballast_weight},
        plates::{
            BarKind, Loading, PlateError, gcd, plate_notes, plates_per_bar, sorted_plates,
            stack_weights,
        },
    },
    utils::weight::to_kg,
};

/// What can't be loaded in a workout with those `steps`, in order, whether its exercises have
/// automatic notes or not. Each issue comes once, with the steps of every superset that has it.
pub(in crate::logic) async fn loading_issues(
    conn: &Connection,
    steps: &[WorkoutStep],
) -> rusqlite_orm::errors::Result<Vec<LoadingIssue>> {
    Ok(Gym::load(conn).await?.issues(steps))
}

/// The enabled workouts with something that can't be loaded, by id.
pub(in crate::logic::workouts) async fn unloadable_workouts(
    conn: &Connection,
) -> rusqlite_orm::errors::Result<Vec<u16>> {
    let gym = Gym::load(conn).await?;
    Ok(enabled_steps(conn)
        .await?
        .into_iter()
        .filter(|(_, steps)| gym.has_issues(steps))
        .map(|(workout, _)| workout)
        .collect())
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
    let gym = Gym::load(conn).await?;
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
            let mut issues = gym.issues(&steps);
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

    /// Closest weights below and above the one of `loading` it could have on its own, in kg.
    fn nearest_weights(&self, loading: &Loading) -> Vec<f32> {
        // Plates only add up to multiples of their common divisor, twice that on a barbell, which
        // takes the same on both sides. Ruling the rest out first spares solving most weights
        let bar = &self.inventory.bars[loading.bar];
        if bar.kind == BarKind::AdjustableDumbbell {
            return nearest_selectable(loading, &bar.weights);
        }
        let unit = sorted_plates(&self.inventory.plates)
            .iter()
            .fold(0, |unit, p| gcd(unit, p.weight));
        let step = u32::from(unit) * if bar.kind == BarKind::Barbell { 2 } else { 1 };
        let loadable = |&weight: &u16| {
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

        let below = (1..loading.weight.min(heaviest.saturating_add(1)))
            .rev()
            .find(loadable);
        let above = (loading.weight.saturating_add(1)..=heaviest).find(loadable);
        below.into_iter().chain(above).map(to_kg).collect()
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

        // Those an exercise can weigh, in tenths of a kg
        let weights: Vec<u16> = stack_weights(&self.bands)
            .into_iter()
            .filter(|w| w.is_multiple_of(10))
            .filter_map(|w| u16::try_from(w / 10).ok())
            .collect();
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
}

/// Closest weights below and above the one of `loading` it could have by selecting one of `weights`,
/// in hundredths of a kg, the lightest first, on its adjustable dumbbells. In kg.
fn nearest_selectable(loading: &Loading, weights: &[u16]) -> Vec<f32> {
    let ballast = loading.ballast.as_ref().map_or(0, |b| u32::from(b.weight));
    // Those an exercise can weigh, in tenths of a kg
    let totals: Vec<u16> = weights
        .iter()
        .map(|&weight| u32::from(weight) * u32::from(loading.bars) + ballast)
        .filter(|total| total.is_multiple_of(10))
        .filter_map(|total| u16::try_from(total / 10).ok())
        .collect();
    let below = totals.iter().rfind(|&&total| total < loading.weight);
    let above = totals.iter().find(|&&total| total > loading.weight);
    below.into_iter().chain(above).copied().map(to_kg).collect()
}

fn loaded_exercise(step: &WorkoutStep) -> Option<LoadedExercise> {
    Some(LoadedExercise {
        ex_cat: step.ex_cat?,
        ex_id: step.ex_id?,
    })
}
