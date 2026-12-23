use std::collections::HashMap;

use rusqlite_orm::{rusqlite::Connection, types::value::Value};
use tauri_plugin_log::log::info;

use crate::{
    dao::{
        activity::Activity, activity_step::ActivityStep, exercise::Exercise, workout::Workout,
        workout_planning::WorkoutPlanning, workout_step::WorkoutStep,
    },
    dto::{
        split_muscles,
        workouts::{
            PlanResult, WorkoutActivity, WorkoutDetails, WorkoutListItem, WorkoutPlanListItem,
        },
    },
    logic::workouts::helpers::loading_issues::loading_issues,
};

/// Activity stats of a workout, accumulated over its activities.
#[derive(Default)]
struct WorkoutStats {
    activities: u32,
    total_time: u32,
    latest_activity: Option<u32>,
    total_load: f32,
    /// Activities `total_load` adds up: those registered by hand have none
    load_activities: u32,
}

/// Every workout with its activity stats (count, average time and load, latest date), by name.
pub(crate) async fn workout_list(
    conn: &Connection,
) -> rusqlite_orm::errors::Result<Vec<WorkoutListItem>> {
    let workouts = Workout::get_all(conn).await?;
    let activities = Activity::get_workout_activities(conn).await?;

    let mut workout_stats: HashMap<u16, WorkoutStats> = workouts
        .iter()
        .map(|w| (w.id, WorkoutStats::default()))
        .collect();

    for s in &activities {
        let Some(stats) = s.workout.and_then(|id| workout_stats.get_mut(&id)) else {
            continue;
        };
        stats.activities += 1;
        stats.total_time += s.timer_time;
        stats.latest_activity.get_or_insert(s.date);
        if s.training_load > 0.0 {
            stats.total_load += s.training_load;
            stats.load_activities += 1;
        }
    }

    let with_steps = WorkoutStep::get_workouts_with_steps(conn).await?;

    let mut res: Vec<_> = workouts
        .into_iter()
        .map(|workout| {
            let stats = workout_stats.remove(&workout.id).unwrap_or_default();
            WorkoutListItem {
                id: workout.id,
                has_steps: with_steps.contains(&workout.id),
                enabled: workout.enabled,
                activities: stats.activities,
                avg_time: stats.total_time.checked_div(stats.activities).unwrap_or(0),
                avg_load: if stats.load_activities > 0 {
                    stats.total_load / stats.load_activities as f32
                } else {
                    0.0
                },
                load_activities: stats.load_activities,
                latest_activity: stats.latest_activity,
                name: workout.name,
            }
        })
        .collect();

    res.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(res)
}

/// The workout with its steps, worked muscles and every activity with its volume.
pub(crate) async fn workout_details(
    conn: &Connection,
    id: u16,
) -> rusqlite_orm::errors::Result<WorkoutDetails> {
    info!("Getting details for workout {}", id);

    let workout = Workout::get_with_steps(conn, id)
        .await?
        .unwrap_or_else(|| panic!("Workout {id} not found"));
    let activities = Activity::get_by_workout(conn, id).await?;

    let mut exercises = Exercise::get_by_workout(conn, id).await?;
    Exercise::fill_muscles(conn, &mut exercises).await?;
    let (primary_muscles, secondary_muscles) = split_muscles(&exercises);

    let latest = activities.first().map(|latest| latest.date);
    let mut count = 0_u32;
    let mut time = 0_u32;
    let mut volume = 0_f32;

    let totals_by_activity = ActivityStep::get_totals_by_activity(conn, id).await?;

    let mut activity_list = Vec::new();
    for activity in &activities {
        let totals = totals_by_activity
            .get(&activity.date)
            .copied()
            .unwrap_or_default();
        let local_volume = totals.volume;
        // Hidden activities are listed but left out of the averages
        if !activity.hide_stats {
            count += 1;
            time += activity.timer_time;
            volume += local_volume;
        }
        let mut wk_sess = WorkoutActivity::from(activity);
        wk_sess.volume = local_volume;
        wk_sess.volume_ref = totals.volume_ref;
        wk_sess.reps = totals.reps;
        wk_sess.reps_ref = totals.reps_ref;
        wk_sess.time_ref = totals.time_ref.round() as u32;
        activity_list.push(wk_sess);
    }

    let loading_issues = loading_issues(conn, &workout.steps).await?;

    let details = WorkoutDetails {
        id,
        name: workout.name,
        avg_time: time.checked_div(count).unwrap_or(0),
        latest_activity: latest,
        avg_volume: if count > 0 {
            volume / count as f32
        } else {
            0.0
        },
        activity_count: count,
        activities: activity_list,
        enabled: workout.enabled,
        progression: workout.progression,
        auto_notes: workout.auto_notes,
        notes: workout.notes,
        steps: workout.steps,
        primary_muscles,
        secondary_muscles,
        loading_issues,
    };

    Ok(details)
}

/// Every plan, with the stats of the activity that fulfilled it when done.
pub(crate) async fn planned_workouts(
    conn: &Connection,
) -> rusqlite_orm::errors::Result<Vec<WorkoutPlanListItem>> {
    let plans = WorkoutPlanning::get_all(conn).await?;

    let dates: Vec<Value> = plans
        .iter()
        .filter_map(|plan| plan.activity.map(Into::into))
        .collect();
    let results: HashMap<u32, PlanResult> = if dates.is_empty() {
        HashMap::new()
    } else {
        Activity::get_by_dates(conn, &dates)
            .await?
            .iter()
            .map(|a| (a.date, PlanResult::from(a)))
            .collect()
    };

    Ok(plans
        .iter()
        .map(|plan| WorkoutPlanListItem {
            result: plan.activity.and_then(|a| results.get(&a).cloned()),
            ..WorkoutPlanListItem::from(plan)
        })
        .collect())
}
