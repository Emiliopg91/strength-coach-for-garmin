use rusqlite_orm::database::DatabasePool;

use crate::{
    dao::settings::{self, DistanceUnit, SettingKey, WeightUnit},
    utils::translations::Languages,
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
    BodyMetrics,
    Health,
}

impl HelpPage {
    #[cfg(test)]
    pub const ALL: [Self; 6] = [
        Self::Home,
        Self::Activities,
        Self::Workouts,
        Self::Exercises,
        Self::BodyMetrics,
        Self::Health,
    ];

    /// Name of the page in the published wiki: its title with dashes, see
    /// `resources/scripts/build_wiki.py`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "Home-and-training-load",
            Self::Activities => "Activities",
            Self::Workouts => "Workouts-and-planning",
            Self::Exercises => "Exercises-and-progression",
            Self::BodyMetrics => "Body-metrics",
            Self::Health => "Health",
        }
    }
}

#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub distance_unit: DistanceUnit,
    pub weight_unit: WeightUnit,
    pub start_boot: bool,
    /// Whether the activities and body metrics of Garmin Connect are imported when the app starts
    pub sync_on_start: bool,
    pub language: Languages,
}

impl Settings {
    /// Reads every persisted setting, falling back to its default when unset.
    pub async fn load(database: &DatabasePool) -> Self {
        Self {
            distance_unit: settings::Settings::get_distance_unit(database).await,
            language: settings::Settings::get_language(database).await,
            start_boot: settings::Settings::get_start_on_boot(database).await,
            sync_on_start: settings::Settings::get_sync_on_start(database).await,
            weight_unit: settings::Settings::get_weight_unit(database).await,
        }
    }

    /// Persists the setting `key` alone, as it is in `self`.
    pub async fn save_setting(
        &self,
        database: &DatabasePool,
        key: SettingKey,
    ) -> rusqlite_orm::errors::Result<()> {
        let value = match key {
            SettingKey::DistanceUnit => self.distance_unit.to_string(),
            SettingKey::WeightUnit => self.weight_unit.to_string(),
            SettingKey::StartOnBoot => self.start_boot.to_string(),
            SettingKey::SyncOnStart => self.sync_on_start.to_string(),
            SettingKey::Language => self.language.to_string(),
            // Not one of these settings: the app stores it on its own
            SettingKey::Version => return Ok(()),
        };
        settings::Settings::set(database, key, value).await
    }
}
