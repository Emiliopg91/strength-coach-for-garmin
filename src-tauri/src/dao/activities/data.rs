use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, value::Value, where_clause::Where},
};
use serde::{Deserialize, Serialize};

use crate::dao::activities::{ActivityRepository, entity::columns as activity_cols};

#[derive(Entity, Clone, Deserialize, Serialize)]
#[entity("activity_data")]
#[primary_key(activity)]
pub struct ActivityData {
    pub activity: u32,
    pub heart_rates: Option<Vec<u8>>,
    pub coordinates: Option<Vec<u8>>,
    pub speeds: Option<Vec<u8>>,
    /// Heart rate zones of the whole activity, packed by `build_hr_zones_blob`
    pub hr_zones: Option<Vec<u8>>,
    /// Seconds since the start of the activity of each record, aligned with the samples of the
    /// other series and packed by `build_record_times_blob`; `None` in activities imported before
    /// it was stored
    pub record_times: Option<Vec<u8>>,
}

/// Heart rate zones of an activity, as the device computed them. Vectors instead of arrays, which
/// the TypeScript bindings generator doesn't support: `get_hr_zones` checks their lengths.
#[tauri_rs_ts_ipc::model]
#[derive(Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HrZones {
    /// Lower boundary of each of the 5 zones and, last, the upper one of zone 5 (the max heart
    /// rate), in bpm
    pub boundaries: Vec<u8>,
    /// Seconds spent in each of the 5 zones; zone 1 also holds the time below it
    pub times: Vec<u32>,
}

impl ActivityData {
    pub const INVALID_HEAR_RATE: u8 = u8::MAX;
    pub const INVALID_POSITION: i32 = i32::MAX;
    pub const INVALID_SPEED: f64 = -1_f64;

    pub const SEMICIRCLE_TO_DEGREES: f64 = 180.0 / (2_i64.pow(31) as f64);

    pub fn new(activity: u32) -> Self {
        Self {
            activity,
            coordinates: None,
            heart_rates: None,
            speeds: None,
            hr_zones: None,
            record_times: None,
        }
    }

    /// Packs `zones` as its 6 boundaries followed by its 5 times as big-endian `u32`.
    pub fn build_hr_zones_blob(zones: &HrZones) -> Vec<u8> {
        let mut blob = zones.boundaries.clone();
        for time in &zones.times {
            blob.extend_from_slice(&time.to_be_bytes());
        }
        blob
    }

    /// Unpacks the heart rate zones blob; `None` without zones or if it isn't a valid one.
    pub fn get_hr_zones(&self) -> Option<HrZones> {
        let blob = self.hr_zones.as_deref()?;
        let (boundaries, times) = blob.split_first_chunk::<6>()?;
        let (times, []) = times.as_chunks::<4>() else {
            return None;
        };
        (times.len() == 5).then(|| HrZones {
            boundaries: boundaries.to_vec(),
            times: times.iter().map(|t| u32::from_be_bytes(*t)).collect(),
        })
    }

    /// Unpacks the raw byte blob into (lat, lon) pairs in semicircles.
    pub fn get_coordinates_semicircle(&self) -> Option<Vec<Option<(i32, i32)>>> {
        self.coordinates.as_ref().map(|records| {
            records
                .as_chunks::<8>()
                .0
                .iter()
                .map(|chunk| {
                    let lat = i32::from_be_bytes(chunk[0..4].try_into().unwrap());
                    let lon = i32::from_be_bytes(chunk[4..8].try_into().unwrap());
                    if lat != Self::INVALID_POSITION && lon != Self::INVALID_POSITION {
                        Some((lat, lon))
                    } else {
                        None
                    }
                })
                .collect()
        })
    }
    /// Unpacks the raw byte blob into (lat, lon) pairs converted to degrees.
    pub fn get_coordinates_degrees(&self) -> Option<Vec<Option<(f64, f64)>>> {
        self.get_coordinates_semicircle().map(|semicircles| {
            semicircles
                .into_iter()
                .map(|p| {
                    p.map(|p| {
                        (
                            p.0 as f64 * Self::SEMICIRCLE_TO_DEGREES,
                            p.1 as f64 * Self::SEMICIRCLE_TO_DEGREES,
                        )
                    })
                })
                .collect()
        })
    }
    /// Build blob from semicircles coordinates Vec
    pub fn build_coordinates_blob(values: &[(i32, i32)]) -> Vec<u8> {
        let mut coords = Vec::new();

        for (latitude, longitude) in values {
            coords.extend_from_slice(&latitude.to_be_bytes());
            coords.extend_from_slice(&longitude.to_be_bytes());
        }

        coords
    }

    /// Unpacks the speeds Blob into Vec
    pub fn get_speeds(&self) -> Option<Vec<Option<f64>>> {
        self.speeds.as_ref().map(|records| {
            records
                .as_chunks::<8>()
                .0
                .iter()
                .map(|chunk| {
                    let val = f64::from_be_bytes(*chunk);
                    (val != Self::INVALID_SPEED).then_some(val)
                })
                .collect()
        })
    }
    /// Build blob from speeds Vec
    pub fn build_speeds_blob(value: &[f64]) -> Vec<u8> {
        value.iter().flat_map(|speed| speed.to_be_bytes()).collect()
    }

    /// Packs the record times as big-endian `u32`.
    pub fn build_record_times_blob(times: &[u32]) -> Vec<u8> {
        times.iter().flat_map(|time| time.to_be_bytes()).collect()
    }

    /// Unpacks the record times, in seconds since the start of the activity.
    pub fn get_record_times(&self) -> Option<Vec<u32>> {
        self.record_times.as_deref().map(|blob| {
            blob.as_chunks::<4>()
                .0
                .iter()
                .map(|t| u32::from_be_bytes(*t))
                .collect()
        })
    }

    /// Unpacks the heart rate Blob into Vec
    pub fn get_heart_rates(&self) -> Option<Vec<Option<u8>>> {
        self.heart_rates.as_ref().map(|records| {
            records
                .iter()
                .copied()
                .map(|val| {
                    if val < Self::INVALID_HEAR_RATE {
                        Some(val)
                    } else {
                        None
                    }
                })
                .collect()
        })
    }
}

impl ActivityData {
    /// Additional data of every activity in `dates`, unordered.
    pub async fn get_by_activities(
        conn: &Connection,
        dates: &[Value],
    ) -> rusqlite_orm::errors::Result<Vec<ActivityData>> {
        ActivityDataRepository::select()
            .where_(Where::In(entity::columns::ACTIVITY, dates.to_vec()))
            .fetch_in(conn)
            .await
    }

    /// Unnamed activities recorded with GPS, newest first, to name them after their location.
    pub async fn get_pending_geolocation(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<Vec<u32>> {
        let unnamed_activities = ActivityRepository::select()
            .columns(&[activity_cols::DATE])
            .where_(Where::Eq(activity_cols::NAME, "".into()))
            .to_subquery();

        Ok(ActivityDataRepository::select()
            .columns(&[entity::columns::ACTIVITY])
            .where_(Where::And(vec![
                Where::InSub(entity::columns::ACTIVITY, unnamed_activities),
                Where::NotNull(entity::columns::COORDINATES),
            ]))
            .order_by(OrderBy::Desc(entity::columns::ACTIVITY))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|row| row.get_u32(entity::columns::ACTIVITY.as_ref()))
            .collect())
    }

    /// Coordinates of the activities started at any of `dates`, newest first.
    pub async fn get_coordinates(
        conn: &Connection,
        dates: &[u32],
    ) -> rusqlite_orm::errors::Result<Vec<ActivityData>> {
        if dates.is_empty() {
            return Ok(Vec::new());
        }
        ActivityDataRepository::select()
            .columns(&[entity::columns::ACTIVITY, entity::columns::COORDINATES])
            .where_(Where::In(
                entity::columns::ACTIVITY,
                dates.iter().map(|d| (*d).into()).collect(),
            ))
            .order_by(OrderBy::Desc(entity::columns::ACTIVITY))
            .fetch_in(conn)
            .await
            .map(|rows| {
                rows.into_iter()
                    .map(|row| {
                        let mut add_data =
                            ActivityData::new(row.get_u32(entity::columns::ACTIVITY.as_ref()));
                        add_data.coordinates =
                            row.get_blob_nullable(entity::columns::COORDINATES.as_ref());
                        add_data
                    })
                    .collect()
            })
    }
}
