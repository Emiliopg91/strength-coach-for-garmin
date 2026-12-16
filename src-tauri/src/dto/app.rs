use rusqlite_orm::{dao::Repository, database::DatabasePool};
use serde::{Deserialize, Serialize};

use crate::{
    dao::settings::{self, DistanceUnit, Gender, SettingsRepository, WeightUnit, settings_keys},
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
        Self {
            distance_unit: settings::Settings::get_distance_unit(database).await,
            language: settings::Settings::get_language(database).await,
            start_boot: settings::Settings::get_start_on_boot(database).await,
            sync_on_start: settings::Settings::get_sync_on_start(database).await,
            weight_unit: settings::Settings::get_weight_unit(database).await,
            gender: settings::Settings::get_gender(database).await,
            birth_date: settings::Settings::get_birth_date(database).await,
            height: settings::Settings::get_height(database).await,
        }
    }

    /// Persists every setting, all or none.
    pub async fn save(&self, database: &DatabasePool) -> rusqlite_orm::errors::Result<()> {
        let values = [
            (settings_keys::DISTANCE_UNIT, self.distance_unit.to_string()),
            (settings_keys::WEIGHT_UNIT, self.weight_unit.to_string()),
            (settings_keys::START_ON_BOOT, self.start_boot.to_string()),
            (settings_keys::SYNC_ON_START, self.sync_on_start.to_string()),
            (settings_keys::LANGUAGE, self.language.to_string()),
            // Empty when not given, like the birth date and the height
            (
                settings_keys::GENDER,
                self.gender.map(|g| g.to_string()).unwrap_or_default(),
            ),
            // Empty when not given
            (
                settings_keys::BIRTH_DATE,
                self.birth_date.clone().unwrap_or_default(),
            ),
            (
                settings_keys::HEIGHT,
                self.height.map(|h| h.to_string()).unwrap_or_default(),
            ),
        ];
        database
            .run_in_transaction(async move |tx| {
                for (name, value) in values {
                    SettingsRepository::insert()
                        .or_replace()
                        .item(&mut settings::Settings {
                            name: name.to_string(),
                            value,
                        })
                        .execute_in(tx)
                        .await?;
                }
                Ok(())
            })
            .await
    }
}
