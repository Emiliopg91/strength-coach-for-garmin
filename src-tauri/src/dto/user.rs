use crate::dao::user::{DailyActivity, Gender, UserKey, WeightGoal};

/// Gender, height and birth date of a user, as stored or as told by the activities or Connect.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Default, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UserData {
    pub gender: Option<Gender>,
    /// In centimeters
    pub height: Option<u16>,
    /// As `YYYY-MM-DD`
    pub birth_date: Option<String>,
    pub daily_activity: DailyActivity,
    pub weight_goal: WeightGoal,
}

impl UserData {
    /// The value `key` as it is stored, `None` if not given or if it is one of the settings.
    pub fn value(&self, key: UserKey) -> Option<String> {
        match key {
            UserKey::Gender => self.gender.map(|g| g.to_string()),
            UserKey::BirthDate => self.birth_date.clone(),
            UserKey::DailyActivity => Some(self.daily_activity.to_string()),
            UserKey::Height => self.height.map(|h| h.to_string()),
            UserKey::WeightGoal => Some(self.weight_goal.to_string()),
            UserKey::AutoSync
            | UserKey::DistanceUnit
            | UserKey::Language
            | UserKey::SyncOnStart
            | UserKey::WeightUnit => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.gender.is_none() && self.height.is_none() && self.birth_date.is_none()
    }
}
