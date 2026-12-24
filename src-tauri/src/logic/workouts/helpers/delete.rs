use rusqlite_orm::rusqlite::Transaction;

use crate::{
    dao::{
        workout::Workout, workout_planning::WorkoutPlanning,
        workout_planning_deleted::WorkoutPlanningDeleted,
    },
    logic::exercises::helpers::progressions::progression_suggestions,
};

/// What `apply_delete_workout` leaves to do out of the database.
pub(in crate::logic::workouts) struct DeletedWorkout {
    pub name: String,
    /// Whether it had plans not done yet from today on, so the schedule of the devices changes.
    pub planned: bool,
    /// Whether any progression suggestion is left.
    pub any_progression: bool,
}

/// Deletes the workout `id` with its steps and plans, keeping its activities. It stays flagged as deleted
/// until its copies are removed from Connect and the devices, so it's retried if they can't be reached
/// now. `None` if there is no such workout.
pub(in crate::logic::workouts) async fn apply_delete_workout(
    tx: &Transaction<'_>,
    id: u16,
    today: u32,
) -> rusqlite_orm::errors::Result<Option<DeletedWorkout>> {
    let Some(workout) = Workout::get(tx, id).await? else {
        return Ok(None);
    };

    let plans = WorkoutPlanning::get_by_workout(tx, id).await?;
    for schedule in plans.iter().filter_map(|plan| plan.connect_id.as_deref()) {
        WorkoutPlanningDeleted::add(tx, schedule).await?;
    }
    Workout::mark_deleted(tx, id).await?;

    Ok(Some(DeletedWorkout {
        planned: plans
            .iter()
            .any(|plan| plan.activity.is_none() && plan.date >= today),
        any_progression: !progression_suggestions(tx).await?.is_empty(),
        name: workout.name,
    }))
}
