use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::{column_name::ColumnName, order_by::OrderBy, value::Value, where_clause::Where},
};
use serde::{Deserialize, Serialize};

use crate::dao::activity::{ActivityRepository, entity::columns as activity_cols};

#[derive(Entity, Clone, Deserialize, Serialize)]
#[entity("activity_data")]
#[primary_key(activity)]
pub struct ActivityData {
    pub activity: u32,
    pub heart_rates: Option<Vec<u8>>,
    pub hr_zones: Option<Vec<u8>>,
    pub first_coordinates: Option<Vec<u8>>,
}

/// Heart rate zones of an activity, as the device computed them. Vectors instead of arrays, which
/// the TypeScript bindings generator doesn't support: `get_hr_zones` checks their lengths.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HrZones {
    /// Lower boundary of each of the 5 zones and, last, the upper one of zone 5 (the max heart
    /// rate), in bpm
    pub boundaries: Vec<u8>,
    /// Seconds spent in each of the 5 zones; zone 1 also holds the time below it
    pub times: Vec<u32>,
}

impl ActivityData {
    pub const INVALID_HEAR_RATE: u8 = u8::MAX;
    /// Latitude or longitude of a FIT record without a GPS fix.
    pub const INVALID_POSITION: i32 = i32::MAX;
    const SEMICIRCLE_TO_DEGREES: f64 = 180.0 / (1_i64 << 31) as f64;

    pub fn new(activity: u32) -> Self {
        Self {
            activity,
            heart_rates: None,
            hr_zones: None,
            first_coordinates: None,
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

    /// FIT `(lat, lon)` in semicircles to degrees; `None` if either is `INVALID_POSITION`.
    pub fn semicircles_to_degrees((lat, lon): (i32, i32)) -> Option<(f64, f64)> {
        (lat != Self::INVALID_POSITION && lon != Self::INVALID_POSITION).then_some((
            lat as f64 * Self::SEMICIRCLE_TO_DEGREES,
            lon as f64 * Self::SEMICIRCLE_TO_DEGREES,
        ))
    }

    /// `(lat, lon)` in degrees to FIT semicircles. Clamped below `INVALID_POSITION`, which 180°
    /// would otherwise round to.
    pub fn degrees_to_semicircles((lat, lon): (f64, f64)) -> (i32, i32) {
        let to_semicircles = |degrees: f64| {
            (degrees / Self::SEMICIRCLE_TO_DEGREES).round().clamp(
                -(Self::INVALID_POSITION as f64),
                (Self::INVALID_POSITION - 1) as f64,
            ) as i32
        };
        (to_semicircles(lat), to_semicircles(lon))
    }

    /// Packs the first `(lat, lon)` of an activity, in degrees, as two big-endian `f64`.
    pub fn build_first_coordinates_blob((lat, lon): (f64, f64)) -> Vec<u8> {
        let mut blob = lat.to_be_bytes().to_vec();
        blob.extend_from_slice(&lon.to_be_bytes());
        blob
    }

    /// Unpacks the first `(lat, lon)` blob, in degrees; `None` without it or if it isn't valid.
    pub fn get_first_coordinates(&self) -> Option<(f64, f64)> {
        let (lat, lon) = self
            .first_coordinates
            .as_deref()?
            .split_first_chunk::<8>()?;
        let lon: &[u8; 8] = lon.try_into().ok()?;
        Some((f64::from_be_bytes(*lat), f64::from_be_bytes(*lon)))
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
                Where::NotNull(entity::columns::FIRST_COORDINATES),
            ]))
            .order_by(OrderBy::Desc(entity::columns::ACTIVITY))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|row| row.get_u32(entity::columns::ACTIVITY.as_ref()))
            .collect())
    }

    /// First coordinates of the activities started at any of `dates`, newest first.
    pub async fn get_first_coordinates_by_activities(
        conn: &Connection,
        dates: &[u32],
    ) -> rusqlite_orm::errors::Result<Vec<ActivityData>> {
        if dates.is_empty() {
            return Ok(Vec::new());
        }
        ActivityDataRepository::select()
            .columns(&[
                entity::columns::ACTIVITY,
                entity::columns::FIRST_COORDINATES,
            ])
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
                        add_data.first_coordinates =
                            row.get_blob_nullable(entity::columns::FIRST_COORDINATES.as_ref());
                        add_data
                    })
                    .collect()
            })
    }

    /// Data migration of DDL v3: stores the first valid position of the legacy `coordinates`
    /// track, converted to degrees, in `first_coordinates`.
    pub async fn migration_3(tx: &mut Transaction<'_>) -> rusqlite_orm::errors::Result<()> {
        /// Column dropped by DDL v4: every record's `(lat, lon)` in semicircles, as big-endian `i32` pairs.
        const LEGACY_COORDINATES: ColumnName<ActivityData> = ColumnName::new("coordinates");

        let activities: Vec<u32> = ActivityDataRepository::select()
            .columns(&[entity::columns::ACTIVITY])
            .where_(Where::NotNull(LEGACY_COORDINATES))
            .fetch_in(tx)
            .await?
            .iter()
            .map(|row| row.get_u32(entity::columns::ACTIVITY.as_ref()))
            .collect();

        // One activity at a time: the whole tracks of every activity may not fit in memory
        for activity in activities {
            let Some(row) = ActivityDataRepository::select()
                .columns(&[LEGACY_COORDINATES])
                .where_(Where::Eq(entity::columns::ACTIVITY, activity.into()))
                .fetch_one_in(tx)
                .await?
            else {
                continue;
            };
            let Some(first) = row
                .get_blob_nullable(LEGACY_COORDINATES.as_ref())
                .and_then(|blob| {
                    blob.as_chunks::<8>().0.iter().find_map(|chunk| {
                        let (lat, lon) = chunk.split_at(4);
                        Self::semicircles_to_degrees((
                            i32::from_be_bytes(lat.try_into().unwrap()),
                            i32::from_be_bytes(lon.try_into().unwrap()),
                        ))
                    })
                })
            else {
                continue;
            };

            ActivityDataRepository::update()
                .set(
                    entity::columns::FIRST_COORDINATES,
                    Value::Blob(Self::build_first_coordinates_blob(first)),
                )
                .where_(Where::Eq(entity::columns::ACTIVITY, activity.into()))
                .execute_in(tx)
                .await?;
        }

        Ok(())
    }
}
