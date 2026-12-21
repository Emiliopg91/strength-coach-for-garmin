use std::fmt;

use rusqlite_orm::{
    Entity,
    dao::Repository,
    database::DatabasePool,
    rusqlite::{
        ToSql,
        types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef},
    },
    types::value::Value,
};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::{
    ai::types::{Effort, ProviderId},
    utils::{constants, translations::Languages},
};

/// Name of a setting.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingKey {
    /// AI provider of the assistant, empty if it's off
    AiProvider,
    /// Model of the AI provider, empty for its default one
    AiModel,
    AiEffort,
    DistanceUnit,
    Language,
    StartOnBoot,
    SyncOnStart,
    WeightUnit,
    Version,
}

impl SettingKey {
    /// Text the key is stored as.
    pub fn as_str(&self) -> &'static str {
        match self {
            SettingKey::AiProvider => "AiProvider",
            SettingKey::AiModel => "AiModel",
            SettingKey::AiEffort => "AiEffort",
            SettingKey::DistanceUnit => "DistanceUnit",
            SettingKey::Language => "Language",
            SettingKey::StartOnBoot => "StartOnBoot",
            SettingKey::SyncOnStart => "SyncOnStart",
            SettingKey::WeightUnit => "WeightUnit",
            SettingKey::Version => "Version",
        }
    }
}

impl TryFrom<&str> for SettingKey {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "AiProvider" => Ok(SettingKey::AiProvider),
            "AiModel" => Ok(SettingKey::AiModel),
            "AiEffort" => Ok(SettingKey::AiEffort),
            "DistanceUnit" => Ok(SettingKey::DistanceUnit),
            "Language" => Ok(SettingKey::Language),
            "StartOnBoot" => Ok(SettingKey::StartOnBoot),
            "SyncOnStart" => Ok(SettingKey::SyncOnStart),
            "WeightUnit" => Ok(SettingKey::WeightUnit),
            "Version" => Ok(SettingKey::Version),
            other => Err(format!("Invalid SettingKey '{other}'")),
        }
    }
}

impl ToSql for SettingKey {
    fn to_sql(&self) -> rusqlite_orm::rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for SettingKey {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        SettingKey::try_from(value.as_str()?).map_err(|e| FromSqlError::Other(e.into()))
    }
}

impl From<SettingKey> for Value {
    fn from(value: SettingKey) -> Self {
        value.as_str().into()
    }
}

#[derive(Entity, Serialize, Deserialize)]
#[primary_key(name)]
pub struct Settings {
    pub name: SettingKey,
    pub value: String,
}

impl Settings {
    /// Stored value of the setting `name`, `None` if unset or unreadable.
    async fn value(db: &DatabasePool, name: SettingKey) -> Option<String> {
        SettingsRepository::select_by_id(db, name)
            .await
            .ok()
            .flatten()
            .map(|r| r.value)
    }

    /// Persists `value` as the setting `name`.
    pub async fn set(
        db: &DatabasePool,
        name: SettingKey,
        value: impl fmt::Display,
    ) -> rusqlite_orm::errors::Result<()> {
        SettingsRepository::insert()
            .or_replace()
            .item(&mut Settings {
                name,
                value: value.to_string(),
            })
            .execute(db)
            .await
            .map(|_| ())
    }

    /// Reads the persisted weight unit, defaulting to kilograms if unset/invalid.
    pub async fn get_weight_unit(db: &DatabasePool) -> WeightUnit {
        Self::value(db, SettingKey::WeightUnit)
            .await
            .and_then(|v| WeightUnit::try_from(v.as_str()).ok())
            .unwrap_or(WeightUnit::Kilograms)
    }

    /// Reads the persisted distance unit, defaulting to kilometers if unset/invalid.
    pub async fn get_distance_unit(db: &DatabasePool) -> DistanceUnit {
        Self::value(db, SettingKey::DistanceUnit)
            .await
            .and_then(|v| DistanceUnit::try_from(v.as_str()).ok())
            .unwrap_or(DistanceUnit::Kilometers)
    }

    /// Reads the persisted UI language, defaulting to the system language if unset.
    pub async fn get_language(db: &DatabasePool) -> Languages {
        Self::value(db, SettingKey::Language)
            .await
            .map_or(*constants::SYSTEM_LANGUAGE, |v| Languages::from(v.as_str()))
    }

    /// Reads whether launch-on-boot is enabled, defaulting to `false` if unset.
    pub async fn get_start_on_boot(db: &DatabasePool) -> bool {
        Self::flag(db, SettingKey::StartOnBoot).await
    }

    /// Reads whether Garmin Connect is imported when the app starts, defaulting to `false` if unset.
    pub async fn get_sync_on_start(db: &DatabasePool) -> bool {
        Self::flag(db, SettingKey::SyncOnStart).await
    }

    /// Reads the AI provider of the assistant, `None` if it's off or unset.
    pub async fn get_ai_provider(db: &DatabasePool) -> Option<ProviderId> {
        Self::value(db, SettingKey::AiProvider)
            .await
            .and_then(|v| ProviderId::try_from(v.as_str()).ok())
    }

    /// Reads the model of the AI provider, empty for its default one.
    pub async fn get_ai_model(db: &DatabasePool) -> String {
        Self::value(db, SettingKey::AiModel)
            .await
            .unwrap_or_default()
    }

    /// Reads how much the AI model thinks, defaulting to the least.
    pub async fn get_ai_effort(db: &DatabasePool) -> Effort {
        Self::value(db, SettingKey::AiEffort)
            .await
            .and_then(|v| Effort::try_from(v.as_str()).ok())
            .unwrap_or_default()
    }

    /// Boolean setting `name`, `false` if unset/invalid.
    async fn flag(db: &DatabasePool, name: SettingKey) -> bool {
        Self::value(db, name)
            .await
            .and_then(|v| v.parse().ok())
            .unwrap_or(false)
    }

    #[allow(dead_code)]
    /// Reads latest version.
    pub async fn get_version(db: &DatabasePool) -> Version {
        Self::value(db, SettingKey::Version)
            .await
            .and_then(|v| Version::parse(&v).ok())
            .unwrap_or(Version::new(0, 1, 0))
    }
}

#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone)]
pub enum DistanceUnit {
    Kilometers,
    Miles,
}

impl TryFrom<&str> for DistanceUnit {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Kilometers" => Ok(DistanceUnit::Kilometers),
            "Miles" => Ok(DistanceUnit::Miles),
            other => Err(format!("Invalid DistanceUnit '{other}'")),
        }
    }
}

impl fmt::Display for DistanceUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            DistanceUnit::Kilometers => "Kilometers",
            DistanceUnit::Miles => "Miles",
        };
        write!(f, "{s}")
    }
}

#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone, Copy)]
pub enum WeightUnit {
    Kilograms,
    Pounds,
}

impl TryFrom<&str> for WeightUnit {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Kilograms" => Ok(WeightUnit::Kilograms),
            "Pounds" => Ok(WeightUnit::Pounds),
            other => Err(format!("Invalid WeightUnit '{other}'")),
        }
    }
}

impl fmt::Display for WeightUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            WeightUnit::Kilograms => "Kilograms",
            WeightUnit::Pounds => "Pounds",
        };
        write!(f, "{s}")
    }
}
