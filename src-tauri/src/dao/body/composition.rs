use std::collections::BTreeSet;

use rusqlite_orm::{
    Entity,
    dao::Repository,
    database::DatabasePool,
    rusqlite::{Connection, Transaction},
    types::{order_by::OrderBy, where_clause::Where},
};
use serde::{Deserialize, Serialize};

use crate::{garmin::connect::client::WeightEntry, utils::time::local_midnight};

#[derive(Entity, Serialize, Deserialize)]
#[entity("body_composition")]
#[primary_key(date)]
pub struct BodyComposition {
    pub date: u32,
    /// In tenths of a kg; serialized (export) in kg
    #[serde(with = "crate::utils::weight::kg")]
    pub weight: u16,
    pub fat_ratio: f32,
    /// In tenths of a kg; serialized (export) in kg
    #[serde(with = "crate::utils::weight::kg")]
    pub muscle_mass: u16,
    pub water_ratio: f32,
}

impl TryFrom<&WeightEntry> for BodyComposition {
    type Error = ();
    fn try_from(value: &WeightEntry) -> Result<Self, Self::Error> {
        Ok(BodyComposition {
            date: value
                .timestamp_gmt
                .and_then(|ms| local_midnight(ms.div_euclid(1000)))
                .ok_or(())?,
            // Connect reports grams
            weight: grams_to_tenths(value.weight.ok_or(())?),
            // Weight-only entries (plain scales, manual input) lack body composition
            fat_ratio: value.body_fat.unwrap_or(0.0) as f32,
            muscle_mass: grams_to_tenths(value.muscle_mass.unwrap_or(0.0)),
            water_ratio: value.body_water.unwrap_or(0.0) as f32,
        })
    }
}

/// Grams to tenths of a kg, saturating to the `u16` range.
fn grams_to_tenths(grams: f64) -> u16 {
    (grams / 100.0).round() as u16
}

impl BodyComposition {
    /// Lists every body composition entry, newest first.
    pub async fn get_by_range(
        conn: &rusqlite_orm::rusqlite::Connection,
        from_to: Option<(u32, u32)>,
    ) -> rusqlite_orm::errors::Result<Vec<BodyComposition>> {
        let mut query =
            BodyCompositionRepository::select().order_by(OrderBy::Desc(entity::columns::DATE));

        if let Some((from, to)) = from_to {
            query = query.where_(Where::And(vec![
                Where::Gte(entity::columns::DATE, from.into()),
                Where::Lte(entity::columns::DATE, to.into()),
            ]))
        }

        query.fetch_in(conn).await
    }

    /// Stores a new body composition entry.
    pub async fn insert(
        database: &DatabasePool,
        item: &mut BodyComposition,
    ) -> rusqlite_orm::errors::Result<()> {
        BodyCompositionRepository::insert()
            .item(item)
            .execute(database)
            .await
            .map(|_| ())
    }

    /// Deletes the body composition logged on `date`, if any.
    pub async fn delete_on(database: &DatabasePool, date: u32) -> rusqlite_orm::errors::Result<()> {
        BodyCompositionRepository::delete()
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .execute(database)
            .await
            .map(|_| ())
    }

    /// Dates of the stored body composition entries.
    pub async fn get_dates(conn: &Connection) -> rusqlite_orm::errors::Result<BTreeSet<u32>> {
        Ok(BodyCompositionRepository::select()
            .columns(&[entity::columns::DATE])
            .fetch_in(conn)
            .await?
            .iter()
            .map(|row| row.get_u32(entity::columns::DATE.as_ref()))
            .collect())
    }

    /// Stores the `entries` not logged yet (by date); returns how many were added.
    pub async fn insert_new(
        tx: &'_ Transaction<'_>,
        entries: &mut [BodyComposition],
        existing: &BTreeSet<u32>,
    ) -> rusqlite_orm::errors::Result<usize> {
        let mut insert = BodyCompositionRepository::insert().or_replace();
        for entry in entries {
            if !existing.contains(&entry.date) {
                insert = insert.item(entry);
            }
        }
        insert.execute_in(tx).await
    }
}
