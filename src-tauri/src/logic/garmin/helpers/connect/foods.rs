use chrono::{DateTime, Local, NaiveDate};
use rusqlite_orm::database::DatabasePool;

use crate::{
    dao::body::nutrition::Nutrition, garmin::connect::body::health::to_int,
    garmin::connect::client::NutritionLog,
};

/// Local day at `date`, Unix seconds.
pub(in crate::logic::garmin) fn day_at(date: u32) -> Result<NaiveDate, String> {
    DateTime::from_timestamp(date.into(), 0)
        .map(|d| d.with_timezone(&Local).date_naive())
        .ok_or_else(|| "Invalid date".to_string())
}

/// Updates the totals stored of the day at `date` with those of its `log`, returning whether they
/// changed. The food itself isn't stored.
pub(crate) async fn store_logged_totals(
    pool: &DatabasePool,
    date: u32,
    log: &NutritionLog,
) -> Result<bool, String> {
    let eaten = &log.daily_nutrition_content;
    let calories = to_int(eaten.calories);
    let macros = [
        to_int(eaten.protein),
        to_int(eaten.carbs),
        to_int(eaten.fat),
    ];
    pool.run_in_transaction(async move |tx| {
        Ok(Nutrition::set_logged(tx, date, calories, macros).await?)
    })
    .await
    .map_err(|e| e.to_string())
}
