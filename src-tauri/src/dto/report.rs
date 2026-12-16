use serde::Serialize;

use crate::{
    dao::settings::Gender,
    dto::{
        activities::ActivityDetails, body_metrics::BodyMetricListItem, exercises::ExerciseDetails,
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportData {
    pub activities: Vec<ActivityDetails>,
    pub exercises: Vec<ExerciseDetails>,
    pub body_metrics: Vec<BodyMetricListItem>,
    pub user: ReportUser,
}

/// Who the report is of: the profile and its user data, each `None` if not given.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ReportUser {
    pub name: String,
    pub gender: Option<Gender>,
    /// As `YYYY-MM-DD`
    pub birth_date: Option<String>,
    /// In centimeters
    pub height: Option<u16>,
}
