use std::fmt;

use chrono::NaiveDate;
use rusqlite_orm::{
    Entity,
    dao::Repository,
    database::DatabasePool,
    rusqlite::{
        Connection, ToSql,
        types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef},
    },
    types::value::Value,
};
use serde::{Deserialize, Serialize};

use crate::dto::user::UserData;

/// Name of a value of the data of the user or of their interface settings.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserKey {
    AutoSync,
    BirthDate,
    DailyActivity,
    DistanceUnit,
    Gender,
    Height,
    Language,
    SyncOnStart,
    WeightGoal,
    WeightUnit,
}

impl UserKey {
    /// Text the key is stored as.
    pub fn as_str(&self) -> &'static str {
        match self {
            UserKey::AutoSync => "AutoSync",
            UserKey::BirthDate => "BirthDate",
            UserKey::DailyActivity => "DailyActivity",
            UserKey::DistanceUnit => "DistanceUnit",
            UserKey::Gender => "Gender",
            UserKey::Height => "Height",
            UserKey::Language => "Language",
            UserKey::SyncOnStart => "SyncOnStart",
            UserKey::WeightGoal => "WeightGoal",
            UserKey::WeightUnit => "WeightUnit",
        }
    }
}

impl std::str::FromStr for UserKey {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "AutoSync" => Ok(UserKey::AutoSync),
            "BirthDate" => Ok(UserKey::BirthDate),
            "DailyActivity" => Ok(UserKey::DailyActivity),
            "DistanceUnit" => Ok(UserKey::DistanceUnit),
            "Gender" => Ok(UserKey::Gender),
            "Height" => Ok(UserKey::Height),
            "Language" => Ok(UserKey::Language),
            "SyncOnStart" => Ok(UserKey::SyncOnStart),
            "WeightGoal" => Ok(UserKey::WeightGoal),
            "WeightUnit" => Ok(UserKey::WeightUnit),
            other => Err(format!("Invalid UserKey '{other}'")),
        }
    }
}

impl ToSql for UserKey {
    fn to_sql(&self) -> rusqlite_orm::rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for UserKey {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse::<UserKey>()
            .map_err(|e| FromSqlError::Other(e.into()))
    }
}

impl From<UserKey> for Value {
    fn from(value: UserKey) -> Self {
        value.as_str().into()
    }
}

/// Data of the user of the profile and their interface settings: one row per value, empty or missing
/// while not given.
#[derive(Entity, Serialize, Deserialize)]
#[primary_key(name)]
pub struct User {
    pub name: UserKey,
    pub value: String,
}

impl User {
    /// The stored data of the user, unset what is missing, invalid or unreadable.
    pub async fn get(db: &DatabasePool) -> UserData {
        UserRepository::select()
            .fetch(db)
            .await
            .map(UserData::from)
            .unwrap_or_default()
    }

    /// Persists `value` as the value `key` of the data of the user, empty if not given, in `conn`.
    pub async fn set(
        conn: &Connection,
        key: UserKey,
        value: String,
    ) -> rusqlite_orm::errors::Result<()> {
        UserRepository::insert()
            .or_replace()
            .item(&mut User { name: key, value })
            .execute_in(conn)
            .await
            .map(|_| ())
    }

    /// Stores what of `data` the user hasn't set yet, in `conn`. Returns what was stored.
    pub async fn fill(
        conn: &Connection,
        data: &UserData,
    ) -> rusqlite_orm::errors::Result<UserData> {
        let stored = UserData::from(UserRepository::select().fetch_in(conn).await?);
        // The daily activity and the weight goal are only ever chosen by the user
        let filled = UserData {
            daily_activity: DailyActivity::default(),
            weight_goal: WeightGoal::default(),
            gender: data.gender.filter(|_| stored.gender.is_none()),
            height: data.height.filter(|_| stored.height.is_none()),
            birth_date: data
                .birth_date
                .clone()
                .filter(|_| stored.birth_date.is_none()),
        };
        for key in [UserKey::Gender, UserKey::BirthDate, UserKey::Height] {
            if let Some(value) = filled.value(key) {
                Self::set(conn, key, value).await?;
            }
        }
        Ok(filled)
    }
}

impl From<Vec<User>> for UserData {
    fn from(rows: Vec<User>) -> Self {
        let mut data = Self::default();
        for User { name, value } in rows {
            match name {
                UserKey::Gender => data.gender = value.as_str().parse::<Gender>().ok(),
                UserKey::BirthDate => data.birth_date = parse_birth_date(&value).ok().flatten(),
                UserKey::DailyActivity => {
                    data.daily_activity =
                        value.as_str().parse::<DailyActivity>().unwrap_or_default()
                }
                UserKey::Height => data.height = parse_height(&value).ok().flatten(),
                UserKey::WeightGoal => {
                    data.weight_goal = value.as_str().parse::<WeightGoal>().unwrap_or_default()
                }
                // Those of `Settings`
                UserKey::AutoSync
                | UserKey::DistanceUnit
                | UserKey::Language
                | UserKey::SyncOnStart
                | UserKey::WeightUnit => {}
            }
        }
        data
    }
}

/// Gender of the user, for the body the muscles are drawn on.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gender {
    Male,
    Female,
}

impl std::str::FromStr for Gender {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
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

/// How much the user moves through the day, training aside, for the maintenance calories.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum DailyActivity {
    /// Sitting most of the day, factor 1.2
    Sedentary,
    /// On their feet or walking at times, factor 1.35
    #[default]
    Light,
    /// On their feet most of the day, factor 1.5
    Active,
    /// Physical job, factor 1.7
    Physical,
}

impl std::str::FromStr for DailyActivity {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Sedentary" => Ok(DailyActivity::Sedentary),
            "Light" => Ok(DailyActivity::Light),
            "Active" => Ok(DailyActivity::Active),
            "Physical" => Ok(DailyActivity::Physical),
            other => Err(format!("Invalid DailyActivity '{other}'")),
        }
    }
}

impl fmt::Display for DailyActivity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            DailyActivity::Sedentary => "Sedentary",
            DailyActivity::Light => "Light",
            DailyActivity::Active => "Active",
            DailyActivity::Physical => "Physical",
        };
        write!(f, "{s}")
    }
}

/// Change of the body weight per week the user aims at, for the target calories. A half is 0.5 kg,
/// or 1 lb with the weight in pounds, a quarter half of it and an eighth a quarter of it.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum WeightGoal {
    LoseHalf,
    LoseQuarter,
    LoseEighth,
    #[default]
    Maintain,
    GainEighth,
    GainQuarter,
    GainHalf,
}

impl std::str::FromStr for WeightGoal {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "LoseHalf" => Ok(WeightGoal::LoseHalf),
            "LoseQuarter" => Ok(WeightGoal::LoseQuarter),
            "LoseEighth" => Ok(WeightGoal::LoseEighth),
            "Maintain" => Ok(WeightGoal::Maintain),
            "GainEighth" => Ok(WeightGoal::GainEighth),
            "GainQuarter" => Ok(WeightGoal::GainQuarter),
            "GainHalf" => Ok(WeightGoal::GainHalf),
            other => Err(format!("Invalid WeightGoal '{other}'")),
        }
    }
}

impl fmt::Display for WeightGoal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            WeightGoal::LoseHalf => "LoseHalf",
            WeightGoal::LoseQuarter => "LoseQuarter",
            WeightGoal::LoseEighth => "LoseEighth",
            WeightGoal::Maintain => "Maintain",
            WeightGoal::GainEighth => "GainEighth",
            WeightGoal::GainQuarter => "GainQuarter",
            WeightGoal::GainHalf => "GainHalf",
        };
        write!(f, "{s}")
    }
}

#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone)]
pub enum DistanceUnit {
    Kilometers,
    Miles,
}

impl std::str::FromStr for DistanceUnit {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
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

impl std::str::FromStr for WeightUnit {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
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
