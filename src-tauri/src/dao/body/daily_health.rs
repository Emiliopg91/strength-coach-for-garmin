use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::{order_by::OrderBy, where_clause::Where},
};
use serde::{Deserialize, Serialize};

/// Health metrics of one day from Garmin Connect, each `None` when Connect has no value. The sleep
/// and HRV are those of the night ending that morning.
#[derive(Entity, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[entity("daily_health")]
#[primary_key(date)]
pub struct DailyHealth {
    /// Local midnight of the day
    pub date: u32,
    /// Average HRV of the night, in ms
    pub hrv: Option<u16>,
    /// Range of the balanced HRV baseline, in ms
    pub hrv_baseline_low: Option<u16>,
    pub hrv_baseline_high: Option<u16>,
    pub sleep_score: Option<u8>,
    /// Average stress level during the sleep, 0-100
    pub sleep_stress: Option<u8>,
    /// Time in each stage of the sleep and awake during it, in seconds; the stages add up to the
    /// time asleep
    pub deep_sleep_seconds: Option<u32>,
    pub light_sleep_seconds: Option<u32>,
    pub rem_sleep_seconds: Option<u32>,
    pub awake_seconds: Option<u32>,
    /// Falling asleep and waking up, Unix seconds
    pub sleep_start: Option<u32>,
    pub sleep_end: Option<u32>,
    pub steps: Option<u32>,
    /// Steps to reach that day, which Connect may adjust daily
    pub steps_goal: Option<u32>,
    /// Average stress level of the day, 0-100
    pub stress: Option<u8>,
    pub resting_hr: Option<u8>,
    pub body_battery_charged: Option<u8>,
    pub body_battery_drained: Option<u8>,
    pub body_battery_at_wake: Option<u8>,
    /// The last level of the day, or up to the download while it is pending
    pub body_battery_latest: Option<u8>,
    pub moderate_minutes: Option<u16>,
    pub vigorous_minutes: Option<u16>,
    /// Calories eaten, as logged in Connect, in kcal
    pub calories_consumed: Option<u16>,
    /// Calories burned by activity, in kcal
    pub calories_active: Option<u16>,
    /// Calories burned in all, resting and active ones, in kcal
    pub calories_total: Option<u16>,
    /// Macronutrients eaten, in grams: those of the food logged in Connect, or else entered by the
    /// user
    pub protein: Option<u16>,
    pub carbs: Option<u16>,
    pub fat: Option<u16>,
    /// The macronutrients come from Connect, so the user can't change them
    pub macros_logged: bool,
    /// The day wasn't over when downloaded: its totals are partial and it's downloaded again
    pub pending: bool,
}

impl DailyHealth {
    /// Lists the stored days, newest first, optionally between two dates (both included).
    pub async fn get_by_range(
        conn: &Connection,
        from_to: Option<(u32, u32)>,
    ) -> rusqlite_orm::errors::Result<Vec<DailyHealth>> {
        let mut query =
            DailyHealthRepository::select().order_by(OrderBy::Desc(entity::columns::DATE));
        if let Some((from, to)) = from_to {
            query = query.where_(Where::And(vec![
                Where::Gte(entity::columns::DATE, from.into()),
                Where::Lte(entity::columns::DATE, to.into()),
            ]));
        }
        query.fetch_in(conn).await
    }

    /// Date of the newest stored day, if any.
    pub async fn last_date(conn: &Connection) -> rusqlite_orm::errors::Result<Option<u32>> {
        Ok(DailyHealthRepository::select()
            .columns(&[entity::columns::DATE])
            .order_by(OrderBy::Desc(entity::columns::DATE))
            .limit(1)
            .fetch_in(conn)
            .await?
            .first()
            .map(|row| row.get_u32(entity::columns::DATE.as_ref())))
    }

    /// Date of the oldest day still pending, if any.
    pub async fn oldest_pending(conn: &Connection) -> rusqlite_orm::errors::Result<Option<u32>> {
        Ok(DailyHealthRepository::select()
            .columns(&[entity::columns::DATE])
            .where_(Where::Eq(entity::columns::PENDING, true.into()))
            .order_by(OrderBy::Asc(entity::columns::DATE))
            .limit(1)
            .fetch_in(conn)
            .await?
            .first()
            .map(|row| row.get_u32(entity::columns::DATE.as_ref())))
    }

    /// Sets the macronutrients eaten on `date`, in grams; returns whether they were set, which
    /// they aren't if the day isn't stored or has those logged in Connect.
    pub async fn set_macros(
        conn: &Connection,
        date: u32,
        protein: Option<u16>,
        carbs: Option<u16>,
        fat: Option<u16>,
    ) -> rusqlite_orm::errors::Result<bool> {
        let updated = DailyHealthRepository::update()
            .set(entity::columns::PROTEIN, protein.into())
            .set(entity::columns::CARBS, carbs.into())
            .set(entity::columns::FAT, fat.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DATE, date.into()),
                Where::Eq(entity::columns::MACROS_LOGGED, false.into()),
            ]))
            .execute_in(conn)
            .await?;
        Ok(updated > 0)
    }

    /// Stores the `days`, replacing those already stored. Returns how many were written.
    pub async fn upsert(
        tx: &'_ Transaction<'_>,
        days: &mut [DailyHealth],
    ) -> rusqlite_orm::errors::Result<usize> {
        if days.is_empty() {
            return Ok(0);
        }
        let mut insert = DailyHealthRepository::insert().or_replace();
        for day in days {
            insert = insert.item(day);
        }
        insert.execute_in(tx).await
    }
}
