use crate::{
    dao::{
        activities::Activity,
        workouts::{planning::WorkoutPlanning, step::WorkoutStep},
    },
    dto::equipment::LoadingIssue,
};

#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutListItem {
    pub id: u16,
    pub name: String,
    pub latest_activity: Option<u32>,
    pub activities: u32,
    pub avg_time: u32,
    /// Over the activities with load, 0 without any
    pub avg_load: f32,
    /// Activities with load, those `avg_load` is over
    pub load_activities: u32,
    pub enabled: bool,
    pub has_steps: bool,
}

#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutActivity {
    pub date: u32,
    pub volume: f32,
    pub volume_ref: f32,
    pub reps: u32,
    pub reps_ref: u32,
    pub time: u32,
    /// Estimated time of the sets and rests of the activity, in seconds, at the pace of the
    /// activities before it. 0 without sets
    pub time_ref: u32,
    /// Listed, but left out of the workout averages and volume
    pub hide_stats: bool,
}

impl From<&Activity> for WorkoutActivity {
    fn from(value: &Activity) -> Self {
        WorkoutActivity {
            date: value.date,
            volume: 0_f32,
            volume_ref: 0_f32,
            reps: 0,
            reps_ref: 0,
            time: value.timer_time,
            time_ref: 0,
            hide_stats: value.hide_stats,
        }
    }
}

#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutDetails {
    pub id: u16,
    pub name: String,
    pub latest_activity: Option<u32>,
    pub activity_count: u32,
    pub avg_time: u32,
    pub avg_volume: f32,
    pub activities: Vec<WorkoutActivity>,
    pub enabled: bool,
    pub progression: bool,
    /// Zone whose equipment the notes of its steps and its own are generated for, `None` to have none
    /// generated
    pub zone: Option<u16>,
    pub notes: Option<String>,
    pub steps: Vec<WorkoutStep>,
    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,
    /// What can't be loaded with the gym equipment
    pub loading_issues: Vec<LoadingIssue>,
}

/// What a step loaded with a percentage of the 1RM resolves against for an exercise.
#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct PercentLoadBase {
    pub ex_cat: u16,
    pub ex_id: u16,
    /// Best estimated 1RM of the recent sets, in kg
    pub one_rm: f32,
    /// Weight increment of the exercise the load is rounded to, in kg
    pub increment: f32,
}

#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutPlanListItem {
    pub date: u32,
    pub workout: u16,
    pub activity: Option<u32>,
    /// Stats of the activity that fulfilled the plan; `None` while not done, and from
    /// `get_next_planned_workout`, which only returns plans not done
    pub result: Option<PlanResult>,
}

/// Stats of the activity that fulfilled a plan.
#[derive(Clone)]
#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanResult {
    /// Time the activity timer ran, in seconds
    pub time: u32,
    pub load: f32,
}

impl From<&Activity> for PlanResult {
    fn from(value: &Activity) -> Self {
        Self {
            time: value.timer_time,
            load: value.training_load,
        }
    }
}

impl From<&WorkoutPlanning> for WorkoutPlanListItem {
    fn from(value: &WorkoutPlanning) -> Self {
        Self {
            date: value.date,
            workout: value.workout,
            activity: value.activity,
            result: None,
        }
    }
}
