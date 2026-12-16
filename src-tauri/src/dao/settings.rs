use std::fmt;

use chrono::NaiveDate;

use rusqlite_orm::{Entity, dao::Repository, database::DatabasePool, rusqlite::Connection};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::utils::{constants, translations::Languages};

pub mod settings_keys {
    pub const BIRTH_DATE: &str = "birth_date";
    pub const DISTANCE_UNIT: &str = "distance_unit";
    pub const GENDER: &str = "gender";
    pub const HEIGHT: &str = "height";
    pub const LANGUAGE: &str = "language";
    pub const START_ON_BOOT: &str = "start_boot";
    pub const SYNC_ON_START: &str = "sync_on_start";
    pub const WEIGHT_UNIT: &str = "weight_unit";
    pub const VERSION: &str = "version";
}

#[derive(Entity, Serialize, Deserialize)]
#[primary_key(name)]
pub struct Settings {
    pub name: String,
    pub value: String,
}

impl Settings {
    /// Stored value of the setting `name`, `None` if unset or unreadable.
    async fn value(db: &DatabasePool, name: &str) -> Option<String> {
        SettingsRepository::select_by_id(db, name)
            .await
            .ok()
            .flatten()
            .map(|r| r.value)
    }

    /// Persists `value` as the setting `name`.
    pub async fn set(
        db: &DatabasePool,
        name: &str,
        value: impl fmt::Display,
    ) -> rusqlite_orm::errors::Result<()> {
        SettingsRepository::insert()
            .or_replace()
            .item(&mut Settings {
                name: name.to_string(),
                value: value.to_string(),
            })
            .execute(db)
            .await
            .map(|_| ())
    }

    /// Reads the persisted weight unit, defaulting to kilograms if unset/invalid.
    pub async fn get_weight_unit(db: &DatabasePool) -> WeightUnit {
        Self::value(db, settings_keys::WEIGHT_UNIT)
            .await
            .and_then(|v| WeightUnit::try_from(v.as_str()).ok())
            .unwrap_or(WeightUnit::Kilograms)
    }

    /// Reads the persisted distance unit, defaulting to kilometers if unset/invalid.
    pub async fn get_distance_unit(db: &DatabasePool) -> DistanceUnit {
        Self::value(db, settings_keys::DISTANCE_UNIT)
            .await
            .and_then(|v| DistanceUnit::try_from(v.as_str()).ok())
            .unwrap_or(DistanceUnit::Kilometers)
    }

    /// Reads the persisted birth date of the user, `None` if unset/invalid.
    pub async fn get_birth_date(db: &DatabasePool) -> Option<String> {
        Self::value(db, settings_keys::BIRTH_DATE)
            .await
            .and_then(|v| parse_birth_date(&v).ok().flatten())
    }

    /// Reads the persisted height of the user in centimeters, `None` if unset/invalid.
    pub async fn get_height(db: &DatabasePool) -> Option<u16> {
        Self::value(db, settings_keys::HEIGHT)
            .await
            .and_then(|v| parse_height(&v).ok().flatten())
    }

    /// Reads the persisted gender of the user, `None` if unset/invalid.
    pub async fn get_gender(db: &DatabasePool) -> Option<Gender> {
        Self::value(db, settings_keys::GENDER)
            .await
            .and_then(|v| Gender::try_from(v.as_str()).ok())
    }

    /// Stores what of `data` the user hasn't set yet, in `conn`. Returns what was stored.
    pub async fn fill_user_data(
        conn: &Connection,
        data: &UserData,
    ) -> rusqlite_orm::errors::Result<UserData> {
        let mut filled = UserData::default();
        let values = [
            (settings_keys::GENDER, data.gender.map(|g| g.to_string())),
            (settings_keys::HEIGHT, data.height.map(|h| h.to_string())),
            (settings_keys::BIRTH_DATE, data.birth_date.clone()),
        ];
        for (name, value) in values {
            let Some(value) = value else { continue };
            // Saving every setting stores the unset ones empty
            let set = SettingsRepository::select_by_id_in(conn, name)
                .await?
                .is_some_and(|s| !s.value.is_empty());
            if set {
                continue;
            }
            SettingsRepository::insert()
                .or_replace()
                .item(&mut Settings {
                    name: name.to_string(),
                    value,
                })
                .execute_in(conn)
                .await?;
            match name {
                settings_keys::GENDER => filled.gender = data.gender,
                settings_keys::HEIGHT => filled.height = data.height,
                _ => filled.birth_date = data.birth_date.clone(),
            }
        }
        Ok(filled)
    }

    /// Reads the persisted UI language, defaulting to the system language if unset.
    pub async fn get_language(db: &DatabasePool) -> Languages {
        Self::value(db, settings_keys::LANGUAGE)
            .await
            .map_or(*constants::SYSTEM_LANGUAGE, |v| Languages::from(v.as_str()))
    }

    /// Reads whether launch-on-boot is enabled, defaulting to `false` if unset.
    pub async fn get_start_on_boot(db: &DatabasePool) -> bool {
        Self::flag(db, settings_keys::START_ON_BOOT).await
    }

    /// Reads whether Garmin Connect is imported when the app starts, defaulting to `false` if unset.
    pub async fn get_sync_on_start(db: &DatabasePool) -> bool {
        Self::flag(db, settings_keys::SYNC_ON_START).await
    }

    /// Boolean setting `name`, `false` if unset/invalid.
    async fn flag(db: &DatabasePool, name: &str) -> bool {
        Self::value(db, name)
            .await
            .and_then(|v| v.parse().ok())
            .unwrap_or(false)
    }

    #[allow(dead_code)]
    /// Reads latest version.
    pub async fn get_version(db: &DatabasePool) -> Version {
        Self::value(db, settings_keys::VERSION)
            .await
            .and_then(|v| Version::parse(&v).ok())
            .unwrap_or(Version::new(0, 1, 0))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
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

/// Gender of the user, for the body the muscles are drawn on.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
}

impl TryFrom<&str> for Gender {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Male" => Ok(Gender::Male),
            "Female" => Ok(Gender::Female),
            other => Err(format!("Invalid Gender '{other}'")),
        }
    }
}

impl fmt::Display for Gender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Gender::Male => "Male",
            Gender::Female => "Female",
        };
        write!(f, "{s}")
    }
}

/// A birth date as `YYYY-MM-DD`, normalized, or `None` if empty.
pub fn parse_birth_date(value: &str) -> Result<Option<String>, String> {
    if value.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(|date| Some(date.format("%Y-%m-%d").to_string()))
        .map_err(|_| format!("Invalid birth date '{value}'"))
}

/// Shortest and tallest height accepted, in centimeters.
const HEIGHTS: std::ops::RangeInclusive<u16> = 50..=250;

/// A height in centimeters, or `None` if empty.
pub fn parse_height(value: &str) -> Result<Option<u16>, String> {
    if value.is_empty() {
        return Ok(None);
    }
    value
        .parse::<u16>()
        .ok()
        .filter(|cm| HEIGHTS.contains(cm))
        .map(Some)
        .ok_or_else(|| format!("Invalid height '{value}'"))
}

/// What the activities or Connect tell of the user, to fill the profile with it where unset.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct UserData {
    pub gender: Option<Gender>,
    /// In centimeters
    pub height: Option<u16>,
    /// As `YYYY-MM-DD`
    pub birth_date: Option<String>,
}

impl UserData {
    pub fn is_empty(&self) -> bool {
        self.gender.is_none() && self.height.is_none() && self.birth_date.is_none()
    }
}
