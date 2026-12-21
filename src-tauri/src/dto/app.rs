use rusqlite_orm::database::DatabasePool;

use crate::{
    ai::types::{Effort, ProviderId},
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
    /// AI provider of the assistant, `None` if it's off
    pub ai_provider: Option<ProviderId>,
    /// Model of the AI provider, empty for its default one
    pub ai_model: String,
    pub ai_effort: Effort,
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
            ai_provider: settings::Settings::get_ai_provider(database).await,
            ai_model: settings::Settings::get_ai_model(database).await,
            ai_effort: settings::Settings::get_ai_effort(database).await,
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
            SettingKey::AiProvider => self.ai_provider.map(|p| p.to_string()).unwrap_or_default(),
            SettingKey::AiModel => self.ai_model.clone(),
            SettingKey::AiEffort => self.ai_effort.to_string(),
            // Not one of these settings: the app stores it on its own
            SettingKey::Version => return Ok(()),
        };
        settings::Settings::set(database, key, value).await
    }
}
