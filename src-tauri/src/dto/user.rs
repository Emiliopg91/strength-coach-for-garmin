use serde::{Deserialize, Serialize};

use crate::dao::user::{DailyActivity, Gender, UserKey};

/// Gender, height and birth date of a user, as stored or as told by the activities or Connect.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserData {
    pub gender: Option<Gender>,
    /// In centimeters
    pub height: Option<u16>,
    /// As `YYYY-MM-DD`
    pub birth_date: Option<String>,
    pub daily_activity: DailyActivity,
    /// In kilograms
    pub target_weight: Option<f32>,
}

impl UserData {
    /// The value `key` as it is stored, `None` if not given.
    pub fn value(&self, key: UserKey) -> Option<String> {
        match key {
            UserKey::Gender => self.gender.map(|g| g.to_string()),
            UserKey::BirthDate => self.birth_date.clone(),
            UserKey::DailyActivity => Some(self.daily_activity.to_string()),
            UserKey::Height => self.height.map(|h| h.to_string()),
            UserKey::TargetWeight => self.target_weight.map(|kg| kg.to_string()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.gender.is_none() && self.height.is_none() && self.birth_date.is_none()
    }
}
