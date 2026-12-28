use chrono::NaiveDate;
use rusqlite_orm::{database::DatabasePool, rusqlite::Connection};

use crate::{
    dao::body::{health::Health, nutrition::Nutrition},
    dto::body::NutritionItem,
    garmin::connect::{
        client::{DailySummaries, NutritionLog},
        nutrition::{DownloadedNutrition, merge_nutrition},
    },
    logic::garmin::helpers::connect::nutrition::store_nutrition,
    tests::common::test_db,
    utils::time::date_midnight,
};

fn midnight(date: &str) -> u32 {
    date_midnight(NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap()).unwrap()
}

// Trimmed answers of Connect
const SUMMARIES: &str = r#"{"data":[{"calendarDate":"2026-12-21",
    "calories":{"burnedResting":2099,"burnedActive":615,"burnedTotal":2714,"consumedValue":2522}},
    {"calendarDate":"2026-12-22"}]}"#;

fn merged(log: &str) -> Vec<DownloadedNutrition> {
    let summaries: DailySummaries = serde_json::from_str(SUMMARIES).unwrap();
    let log: NutritionLog = serde_json::from_str(log).unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    merge_nutrition(&summaries.data, &[log], today)
}

#[test]
fn the_food_log_prevails_over_the_summary() {
    let from_summary = Nutrition {
        date: midnight("2026-12-21"),
        calories_consumed: Some(2522),
        calories_active: Some(615),
        calories_total: Some(2714),
        pending: Some(false),
        ..Default::default()
    };
    let with_log = |day| DownloadedNutrition {
        day,
        food_log: true,
    };

    assert_eq!(
        merged(
            r#"{"mealDate":"2026-12-21","dailyNutritionContent":{"calories":2848,"carbs":261,"fat":78,"protein":103}}"#
        ),
        vec![
            with_log(Nutrition {
                calories_consumed: Some(2848),
                logged_protein: Some(103),
                logged_carbs: Some(261),
                logged_fat: Some(78),
                ..from_summary.clone()
            }),
            // Today
            DownloadedNutrition {
                day: Nutrition {
                    date: midnight("2026-12-22"),
                    pending: Some(true),
                    ..Default::default()
                },
                food_log: false,
            },
        ]
    );
    // Nothing logged
    for log in [
        r#"{"mealDate":"2026-12-21"}"#,
        r#"{"mealDate":"2026-12-21","dailyNutritionContent":null}"#,
    ] {
        assert_eq!(merged(log)[0], with_log(from_summary.clone()));
    }
    // From MyFitnessPal, without macros
    assert_eq!(
        merged(r#"{"mealDate":"2026-12-21","dailyNutritionContent":{"calories":3086}}"#)[0],
        with_log(Nutrition {
            calories_consumed: Some(3086),
            ..from_summary.clone()
        })
    );
    // No answer
    assert_eq!(
        merged("{}")[0],
        DownloadedNutrition {
            day: from_summary,
            food_log: false
        }
    );
}

/// A day as downloaded, with the calories and macros of its food log.
fn logged(date: &str) -> Nutrition {
    Nutrition {
        date: midnight(date),
        logged_protein: Some(103),
        logged_carbs: Some(261),
        logged_fat: Some(78),
        calories_consumed: Some(2848),
        calories_total: Some(2714),
        pending: Some(false),
        ..Default::default()
    }
}

async fn download(db: &DatabasePool, day: Nutrition, food_log: bool) {
    store_nutrition(db, Ok(vec![DownloadedNutrition { day, food_log }]))
        .await
        .unwrap();
}

async fn enter(db: &DatabasePool, date: &str, [protein, carbs, fat]: [Option<u16>; 3]) {
    let date = midnight(date);
    db.run_in_transaction(async move |tx| {
        Ok(Nutrition::set_macros(tx, date, protein, carbs, fat).await?)
    })
    .await
    .unwrap();
}

async fn stored(db: &DatabasePool) -> Vec<Nutrition> {
    db.run_in_connection(async |conn| Ok(Nutrition::get_by_range(conn, None).await?))
        .await
        .unwrap()
}

#[tokio::test]
async fn the_macros_entered_prevail_over_those_of_connect_until_removed() {
    let db = test_db().await;
    let day = logged("2026-12-20");
    download(&db, day.clone(), true).await;
    assert_eq!(day.macros(), [Some(103), Some(261), Some(78)]);
    assert_eq!(day.calories_eaten(), Some(2848));

    enter(&db, "2026-12-20", [Some(160), Some(200), Some(70)]).await;
    // Kept by the next download
    download(&db, day.clone(), true).await;
    let entered = stored(&db).await.remove(0);
    assert_eq!(entered.macros(), [Some(160), Some(200), Some(70)]);
    // Those of the macros
    assert_eq!(entered.calories_eaten(), Some(2070));
    assert!(NutritionItem::from(&entered).macros_entered);

    // Not given all of them, the calories are those of Connect
    enter(&db, "2026-12-20", [Some(160), None, None]).await;
    let partial = stored(&db).await.remove(0);
    assert_eq!(partial.macros(), [Some(160), None, None]);
    assert_eq!(partial.calories_eaten(), Some(2848));

    enter(&db, "2026-12-20", [None; 3]).await;
    assert_eq!(stored(&db).await, vec![day]);
}

#[tokio::test]
async fn the_days_entered_are_not_taken_for_downloaded() {
    let db = test_db().await;
    let resume = async || {
        db.run_in_connection(async |conn| {
            Ok((
                Nutrition::oldest_pending(conn).await?,
                Nutrition::last_downloaded(conn).await?,
            ))
        })
        .await
        .unwrap()
    };
    enter(&db, "2026-12-21", [Some(100), Some(100), Some(0)]).await;
    assert_eq!(resume().await, (None, None));

    let pending = Nutrition {
        pending: Some(true),
        ..logged("2026-12-20")
    };
    download(&db, pending, true).await;
    let day = Some(midnight("2026-12-20"));
    assert_eq!(resume().await, (day, day));

    // Without anything left, it's gone
    enter(&db, "2026-12-21", [None; 3]).await;
    assert_eq!(stored(&db).await.len(), 1);
}

#[tokio::test]
async fn keeps_the_food_logged_only_while_its_log_is_not_downloaded() {
    let db = test_db().await;
    let day = logged("2026-12-20");
    let without_food = Nutrition {
        logged_protein: None,
        logged_carbs: None,
        logged_fat: None,
        calories_consumed: Some(668),
        ..day.clone()
    };
    download(&db, day.clone(), true).await;
    download(&db, without_food.clone(), false).await;
    assert_eq!(stored(&db).await, vec![day]);

    // Deleted in Connect
    download(&db, without_food.clone(), true).await;
    assert_eq!(stored(&db).await, vec![without_food]);
}

#[tokio::test]
async fn is_downloaded_apart_from_the_health_metrics() {
    let db = test_db().await;
    download(&db, logged("2026-12-20"), true).await;
    let last = db
        .run_in_connection(async |conn| Ok(Health::last_date(conn).await?))
        .await
        .unwrap();
    assert_eq!(last, None);
}

#[test]
fn moves_the_nutrition_out_of_the_health_metrics() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE DAILY_HEALTH (date INTEGER PRIMARY KEY, calories_consumed INTEGER,
             calories_active INTEGER, calories_total INTEGER, pending BOOLEAN NOT NULL,
             protein INTEGER, carbs INTEGER, fat INTEGER);
         INSERT INTO DAILY_HEALTH VALUES (1, 2500, 600, 2700, 0, 160, NULL, 0), (2, NULL, 5, 900, 1, NULL, NULL, NULL);",
    )
    .unwrap();
    conn.execute_batch(include_str!("../../../resources/ddl/020_nutrition.sql"))
        .unwrap();

    let count = |sql: &str| conn.query_row(sql, [], |r| r.get::<_, u32>(0)).unwrap();
    assert_eq!(
        count(
            "SELECT COUNT(*) FROM NUTRITION WHERE date = 1 AND protein = 160 AND carbs IS NULL
             AND fat = 0 AND logged_protein IS NULL AND calories_consumed = 2500
             AND calories_total = 2700 AND NOT pending"
        ),
        1
    );
    assert_eq!(
        count("SELECT COUNT(*) FROM NUTRITION WHERE date = 2 AND protein IS NULL AND pending"),
        1
    );
    assert_eq!(count("SELECT COUNT(*) FROM HEALTH"), 2);
}
