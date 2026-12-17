use crate::{
    dao::user::Gender,
    dto::{
        activities::ActivityDetails, body_metrics::BodyMetricListItem, exercises::ExerciseDetails,
    },
};

#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportData {
    pub activities: Vec<ActivityDetails>,
    pub exercises: Vec<ExerciseDetails>,
    pub body_metrics: Vec<BodyMetricListItem>,
    pub user: ReportUser,
}

/// Who the report is of: the profile and its user data, each `None` if not given.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Default)]
#[serde(rename_all = "camelCase")]
pub struct ReportUser {
    pub name: String,
    pub gender: Option<Gender>,
    /// As `YYYY-MM-DD`
    pub birth_date: Option<String>,
    /// In centimeters
    pub height: Option<u16>,
}
