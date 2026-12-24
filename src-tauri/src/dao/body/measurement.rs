use rusqlite_orm::{
    Entity,
    dao::Repository,
    database::DatabasePool,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};
use serde::{Deserialize, Serialize};

/// Body measurements taken on a day, in millimeters, each `None` if it wasn't measured.
#[derive(Entity, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[entity("body_measurement")]
#[primary_key(date)]
pub struct BodyMeasurement {
    /// Local midnight of the day
    pub date: u32,
    pub neck: Option<u16>,
    pub chest: Option<u16>,
    pub waist: Option<u16>,
    pub hips: Option<u16>,
    pub arm: Option<u16>,
    pub thigh: Option<u16>,
}

impl BodyMeasurement {
    /// Lists the entries, newest first, optionally between two dates (both included).
    pub async fn get_by_range(
        conn: &Connection,
        from_to: Option<(u32, u32)>,
    ) -> rusqlite_orm::errors::Result<Vec<BodyMeasurement>> {
        let mut query =
            BodyMeasurementRepository::select().order_by(OrderBy::Desc(entity::columns::DATE));
        if let Some((from, to)) = from_to {
            query = query.where_(Where::And(vec![
                Where::Gte(entity::columns::DATE, from.into()),
                Where::Lte(entity::columns::DATE, to.into()),
            ]));
        }
        query.fetch_in(conn).await
    }

    /// Stores the entry of a day, replacing the one it had.
    pub async fn save(
        database: &DatabasePool,
        item: &mut BodyMeasurement,
    ) -> rusqlite_orm::errors::Result<()> {
        BodyMeasurementRepository::insert()
            .or_replace()
            .item(item)
            .execute(database)
            .await
            .map(|_| ())
    }

    /// Deletes the entry of `date`, if any.
    pub async fn delete_on(database: &DatabasePool, date: u32) -> rusqlite_orm::errors::Result<()> {
        BodyMeasurementRepository::delete()
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .execute(database)
            .await
            .map(|_| ())
    }
}
