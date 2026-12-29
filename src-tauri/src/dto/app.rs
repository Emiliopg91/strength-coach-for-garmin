use rusqlite_orm::{dao::Repository, database::DatabasePool};

use crate::{
    dao::user::{DistanceUnit, User, UserKey, UserRepository, WeightUnit},
    utils::{constants, translations::Languages},
};

#[tauri_rs_ts_ipc::model(serialize)]
pub enum AppEnvironment {
    Debug,
    Release,
    /// Release build running from an AppImage
    #[cfg_attr(windows, allow(dead_code))]
    AppImage,
}

/// A page of the wiki the help opens.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone, Copy)]
pub enum HelpPage {
    Home,
    Activities,
    Workouts,
    Exercises,
    BodyComposition,
    BodyMeasurements,
    Health,
    Nutrition,
}

impl HelpPage {
    #[cfg(test)]
    pub const ALL: [Self; 8] = [
        Self::Home,
        Self::Activities,
        Self::Workouts,
        Self::Exercises,
        Self::BodyComposition,
        Self::BodyMeasurements,
        Self::Health,
        Self::Nutrition,
    ];

    /// Name of the page in the published wiki: its title with dashes, see
    /// `resources/scripts/build_wiki.py`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "Home-and-training-load",
            Self::Activities => "Activities",
            Self::Workouts => "Workouts-and-planning",
            Self::Exercises => "Exercises-and-progression",
            Self::BodyComposition => "Body-composition",
            Self::BodyMeasurements => "Body-measurements",
            Self::Health => "Health",
            Self::Nutrition => "Nutrition",
        }
    }

    /// Address of the page in the published wiki.
    pub fn url(self) -> String {
        format!("{}/{}", constants::WIKI_URL, self.name())
    }
}

#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub distance_unit: DistanceUnit,
    pub weight_unit: WeightUnit,
    /// Whether the activities and body composition of Garmin Connect are imported when the app starts
    pub sync_on_start: bool,
    /// Whether the data of Garmin Connect is refreshed every few minutes while the app is open
    pub auto_sync: bool,
    pub language: Languages,
}

impl Settings {
    /// Reads the persisted settings, each its default when unset, invalid or unreadable.
    pub async fn load(database: &DatabasePool) -> Self {
        let mut settings = Self {
            distance_unit: DistanceUnit::Kilometers,
            weight_unit: WeightUnit::Kilograms,
            sync_on_start: false,
            auto_sync: true,
            language: *constants::SYSTEM_LANGUAGE,
        };
        let rows = UserRepository::select()
            .fetch(database)
            .await
            .unwrap_or_default();
        for User { name, value } in rows {
            let value = value.as_str();
            match name {
                UserKey::DistanceUnit => {
                    settings.distance_unit = value.parse().unwrap_or(DistanceUnit::Kilometers)
                }
                UserKey::WeightUnit => {
                    settings.weight_unit = value.parse().unwrap_or(WeightUnit::Kilograms)
                }
                UserKey::SyncOnStart => settings.sync_on_start = value == "true",
                UserKey::AutoSync => settings.auto_sync = value == "true",
                UserKey::Language => settings.language = Languages::from(value),
                // Those of `UserData`
                UserKey::BirthDate
                | UserKey::DailyActivity
                | UserKey::Gender
                | UserKey::Height
                | UserKey::WeightGoal => {}
            }
        }
        settings
    }

    /// The setting `key` as it is stored, `None` if it is one of the data of the user.
    pub fn value(&self, key: UserKey) -> Option<String> {
        match key {
            UserKey::DistanceUnit => Some(self.distance_unit.to_string()),
            UserKey::WeightUnit => Some(self.weight_unit.to_string()),
            UserKey::SyncOnStart => Some(self.sync_on_start.to_string()),
            UserKey::AutoSync => Some(self.auto_sync.to_string()),
            UserKey::Language => Some(self.language.to_string()),
            UserKey::BirthDate
            | UserKey::DailyActivity
            | UserKey::Gender
            | UserKey::Height
            | UserKey::WeightGoal => None,
        }
    }
}
