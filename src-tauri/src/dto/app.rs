use rusqlite_orm::database::DatabasePool;
use serde::{Deserialize, Serialize};

use crate::{
    dao::{
        settings::{self, DistanceUnit, SettingKey, WeightUnit},
        user::{Gender, User, UserData, UserKey},
    },
    utils::translations::Languages,
};

#[derive(Serialize)]
pub enum AppEnvironment {
    Debug,
    Release,
    /// Release build running from an AppImage
    #[cfg_attr(windows, allow(dead_code))]
    AppImage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub distance_unit: DistanceUnit,
    pub weight_unit: WeightUnit,
    pub start_boot: bool,
    /// Whether the activities and body metrics of Garmin Connect are imported when the app starts
    pub sync_on_start: bool,
    pub language: Languages,
    /// `None` if not given
    pub gender: Option<Gender>,
    /// As `YYYY-MM-DD`, `None` if not given
    pub birth_date: Option<String>,
    /// In centimeters, `None` if not given
    pub height: Option<u16>,
}

impl Settings {
    /// Reads every persisted setting, falling back to its default when unset.
    pub async fn load(database: &DatabasePool) -> Self {
        let user = User::get(database).await;
        Self {
            distance_unit: settings::Settings::get_distance_unit(database).await,
            language: settings::Settings::get_language(database).await,
            start_boot: settings::Settings::get_start_on_boot(database).await,
            sync_on_start: settings::Settings::get_sync_on_start(database).await,
            weight_unit: settings::Settings::get_weight_unit(database).await,
            gender: user.gender,
            birth_date: user.birth_date,
            height: user.height,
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

    /// Persists the value `key` of the data of the user alone, as it is in `self`.
    pub async fn save_user_value(
        &self,
        database: &DatabasePool,
        key: UserKey,
    ) -> rusqlite_orm::errors::Result<()> {
        let value = UserData {
            gender: self.gender,
            birth_date: self.birth_date.clone(),
            height: self.height,
        }
        .value(key)
        .unwrap_or_default();
        database
            .run_in_transaction(async move |tx| Ok(User::set(tx, key, value).await?))
            .await
    }
}
