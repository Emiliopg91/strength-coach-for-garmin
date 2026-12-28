use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::{order_by::OrderBy, where_clause::Where},
};
use serde::{Deserialize, Serialize};

/// Nutrition of a day: what Garmin Connect tells, each `None` when it has no value, and the
/// macronutrients the user entered, which prevail.
#[derive(Entity, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[entity("nutrition")]
#[primary_key(date)]
pub struct Nutrition {
    /// Local midnight of the day
    pub date: u32,
    /// Macronutrients the user entered, in grams
    pub protein: Option<u16>,
    pub carbs: Option<u16>,
    pub fat: Option<u16>,
    /// Macronutrients of the food logged in Connect, in grams
    pub logged_protein: Option<u16>,
    pub logged_carbs: Option<u16>,
    pub logged_fat: Option<u16>,
    /// Calories eaten according to Connect, in kcal
    pub calories_consumed: Option<u16>,
    /// Calories burned by activity according to Connect, in kcal
    pub calories_active: Option<u16>,
    /// Calories burned in all according to Connect, resting and active ones, in kcal
    pub calories_total: Option<u16>,
    /// The day wasn't over when downloaded: its totals are partial and it's downloaded again.
    /// `None` if it was never downloaded, and only has what the user entered
    pub pending: Option<bool>,
}

impl Nutrition {
    /// Lists the stored days, newest first, optionally between two dates (both included).
    pub async fn get_by_range(
        conn: &Connection,
        from_to: Option<(u32, u32)>,
    ) -> rusqlite_orm::errors::Result<Vec<Nutrition>> {
        let mut query =
            NutritionRepository::select().order_by(OrderBy::Desc(entity::columns::DATE));
        if let Some((from, to)) = from_to {
            query = query.where_(Where::And(vec![
                Where::Gte(entity::columns::DATE, from.into()),
                Where::Lte(entity::columns::DATE, to.into()),
            ]));
        }
        query.fetch_in(conn).await
    }

    /// Date of the newest day downloaded from Connect, if any.
    pub async fn last_downloaded(conn: &Connection) -> rusqlite_orm::errors::Result<Option<u32>> {
        Self::first_date(
            conn,
            Where::NotNull(entity::columns::PENDING),
            OrderBy::Desc(entity::columns::DATE),
        )
        .await
    }

    /// Date of the oldest day still pending, if any.
    pub async fn oldest_pending(conn: &Connection) -> rusqlite_orm::errors::Result<Option<u32>> {
        Self::first_date(
            conn,
            Where::Eq(entity::columns::PENDING, true.into()),
            OrderBy::Asc(entity::columns::DATE),
        )
        .await
    }

    async fn first_date(
        conn: &Connection,
        condition: Where<Nutrition>,
        order: OrderBy<Nutrition>,
    ) -> rusqlite_orm::errors::Result<Option<u32>> {
        Ok(NutritionRepository::select()
            .columns(&[entity::columns::DATE])
            .where_(condition)
            .order_by(order)
            .limit(1)
            .fetch_in(conn)
            .await?
            .first()
            .map(|row| row.get_u32(entity::columns::DATE.as_ref())))
    }

    /// Sets the macronutrients the user entered on `date`, in grams, leaving what comes from Connect.
    /// A day left without either is deleted.
    pub async fn set_macros(
        tx: &'_ Transaction<'_>,
        date: u32,
        protein: Option<u16>,
        carbs: Option<u16>,
        fat: Option<u16>,
    ) -> rusqlite_orm::errors::Result<()> {
        let stored = Self::get_by_range(tx, Some((date, date))).await?.pop();
        let day = Nutrition {
            date,
            protein,
            carbs,
            fat,
            ..stored.unwrap_or_default()
        };
        if day.pending.is_none() && !day.macros_entered() {
            return NutritionRepository::delete()
                .where_(Where::Eq(entity::columns::DATE, date.into()))
                .execute_in(tx)
                .await
                .map(|_| ());
        }
        Self::upsert(tx, &mut [day]).await.map(|_| ())
    }

    /// Sets what was eaten on `date` according to Connect: the calories and the protein, carbohydrates
    /// and fat. Returns whether it changed. A day never downloaded is left alone, as storing it would
    /// make the next sync skip those before it.
    pub async fn set_logged(
        tx: &'_ Transaction<'_>,
        date: u32,
        calories: Option<u16>,
        [protein, carbs, fat]: [Option<u16>; 3],
    ) -> rusqlite_orm::errors::Result<bool> {
        let stored = Self::get_by_range(tx, Some((date, date))).await?.pop();
        let Some(stored) = stored.filter(|day| day.pending.is_some()) else {
            return Ok(false);
        };
        let day = Nutrition {
            calories_consumed: calories,
            logged_protein: protein,
            logged_carbs: carbs,
            logged_fat: fat,
            ..stored.clone()
        };
        if day == stored {
            return Ok(false);
        }
        Self::upsert(tx, &mut [day]).await?;
        Ok(true)
    }

    /// Stores the `days`, replacing those already stored. Returns how many were written.
    pub async fn upsert(
        tx: &'_ Transaction<'_>,
        days: &mut [Nutrition],
    ) -> rusqlite_orm::errors::Result<usize> {
        if days.is_empty() {
            return Ok(0);
        }
        let mut insert = NutritionRepository::insert().or_replace();
        for day in days {
            insert = insert.item(day);
        }
        insert.execute_in(tx).await
    }

    /// Whether the user entered any macronutrient.
    pub fn macros_entered(&self) -> bool {
        self.protein.is_some() || self.carbs.is_some() || self.fat.is_some()
    }

    /// Whether Connect told any macronutrient.
    pub fn macros_logged(&self) -> bool {
        self.logged_protein.is_some() || self.logged_carbs.is_some() || self.logged_fat.is_some()
    }

    /// Protein, carbohydrates and fat eaten, in grams: those entered, as a whole, or else those
    /// logged in Connect.
    pub fn macros(&self) -> [Option<u16>; 3] {
        if self.macros_entered() {
            [self.protein, self.carbs, self.fat]
        } else {
            [self.logged_protein, self.logged_carbs, self.logged_fat]
        }
    }

    /// Calories eaten, in kcal: those of the macronutrients entered, at 4, 4 and 9 per gram, if the
    /// three are given, as the total would fall short otherwise, or else those of Connect.
    pub fn calories_eaten(&self) -> Option<u16> {
        match (self.protein, self.carbs, self.fat) {
            (Some(protein), Some(carbs), Some(fat)) => {
                let kcal = 4 * (u32::from(protein) + u32::from(carbs)) + 9 * u32::from(fat);
                Some(u16::try_from(kcal).unwrap_or(u16::MAX))
            }
            _ => self.calories_consumed,
        }
    }
}
