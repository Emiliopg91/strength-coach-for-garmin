use chrono::NaiveDate;

use crate::{
    dao::body::daily_health::DailyHealth,
    garmin::connect::{
        client::{BodyBatteryReport, DailySummaries, HrvSummaries, NutritionLog, SleepSummary},
        health::merge_daily_health,
    },
    logic::garmin::helpers::connect::health::{first_day_to_fetch, store_health},
    tests::common::test_db,
    utils::time::date_midnight,
};

fn midnight(date: &str) -> u32 {
    date_midnight(NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap()).unwrap()
}

// Trimmed answers of Connect for 2026-12-21
const SUMMARIES: &str = r#"{"data":[{"calendarDate":"2026-12-21","movement":{"steps":{"goal":11100,"value":8256}},
    "heartRate":{"minValue":54,"restingValue":57},"intensityMinutes":{"goal":300,"moderate":28,"vigorous":30},
    "stress":{"avgLevel":42,"maxLevel":94},
    "calories":{"burnedResting":2099,"burnedActive":615,"burnedTotal":2714,"consumedGoal":2550,"consumedValue":2522}},
    {"calendarDate":"2026-12-22","movement":{"steps":{}},"heartRate":{},"intensityMinutes":{},"stress":{"avgLevel":-1}}]}"#;
const SLEEPS: &str = r#"[{"calendarDate":"2026-12-21","sleepTimeSeconds":22380,"sleepEndTimestampGMT":1797836479000,
    "sleepStartTimestampGMT":1797813859000,"deepSleepSeconds":6180,"lightSleepSeconds":14520,"remSleepSeconds":null,
    "avgSleepStress":19.0,"sleepScores":{"overall":{"value":74,"qualifierKey":"FAIR"}}},
    {"calendarDate":null,"sleepTimeSeconds":null,"sleepScores":null}]"#;
const HRVS: &str = r#"{"hrvSummaries":[{"calendarDate":"2026-12-21","weeklyAvg":63,"lastNightAvg":58,
    "baseline":{"lowUpper":57,"balancedLow":60,"balancedUpper":73},"status":"BALANCED"}]}"#;
const BATTERIES: &str = r#"[{"date":"2026-12-21","charged":53,"drained":53,
    "bodyBatteryValuesArray":[[1797807600000,5],[1797836220000,57],[1797836580000,58],[1797864660000,null],[1797884460000,5]]}]"#;

#[test]
fn merges_the_health_endpoints_by_day() {
    let summaries: DailySummaries = serde_json::from_str(SUMMARIES).unwrap();
    let sleeps: Vec<SleepSummary> = serde_json::from_str(SLEEPS).unwrap();
    let hrvs: HrvSummaries = serde_json::from_str(HRVS).unwrap();
    let batteries: Vec<BodyBatteryReport> = serde_json::from_str(BATTERIES).unwrap();

    let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    let days = merge_daily_health(
        &summaries.data,
        &sleeps,
        &hrvs.hrv_summaries,
        &batteries,
        &[],
        today,
    );

    assert_eq!(
        days,
        vec![
            DailyHealth {
                date: midnight("2026-12-21"),
                hrv: Some(58),
                hrv_baseline_low: Some(60),
                hrv_baseline_high: Some(73),
                sleep_score: Some(74),
                sleep_stress: Some(19),
                deep_sleep_seconds: Some(6180),
                // What the other stages leave of the time asleep
                light_sleep_seconds: Some(14520),
                rem_sleep_seconds: Some(1680),
                // What the time asleep leaves of the time in bed
                awake_seconds: Some(240),
                sleep_start: Some(1797813859),
                sleep_end: Some(1797836479),
                steps: Some(8256),
                steps_goal: Some(11100),
                stress: Some(42),
                resting_hr: Some(57),
                body_battery_charged: Some(53),
                body_battery_drained: Some(53),
                // Last level logged before the end of the sleep
                body_battery_at_wake: Some(57),
                body_battery_latest: Some(5),
                moderate_minutes: Some(28),
                vigorous_minutes: Some(30),
                calories_consumed: Some(2522),
                calories_active: Some(615),
                calories_total: Some(2714),
                protein: None,
                carbs: None,
                fat: None,
                macros_logged: false,
                pending: false,
            },
            // Today, still without data, with a negative stress meaning not enough of it
            DailyHealth {
                date: midnight("2026-12-22"),
                pending: true,
                ..Default::default()
            },
        ]
    );
}

#[test]
fn the_food_log_prevails_over_the_calories_of_the_summary() {
    let consumed = |log: &str| {
        let summaries: DailySummaries = serde_json::from_str(SUMMARIES).unwrap();
        let log: NutritionLog = serde_json::from_str(log).unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        merge_daily_health(&summaries.data, &[], &[], &[], &[log], today)[0].calories_consumed
    };

    assert_eq!(
        consumed(
            r#"{"mealDate":"2026-12-21","dailyNutritionContent":{"calories":2848,"carbs":261}}"#
        ),
        Some(2848)
    );
    // Nothing logged, or no answer
    assert_eq!(consumed(r#"{"mealDate":"2026-12-21"}"#), Some(2522));
    assert_eq!(
        consumed(r#"{"mealDate":"2026-12-21","dailyNutritionContent":null}"#),
        Some(2522)
    );
    assert_eq!(consumed("{}"), Some(2522));
}

fn day(date: &str, steps: u32, pending: bool) -> DailyHealth {
    DailyHealth {
        date: midnight(date),
        steps: Some(steps),
        pending,
        ..Default::default()
    }
}

async fn upsert(db: &rusqlite_orm::database::DatabasePool, mut days: Vec<DailyHealth>) {
    db.run_in_transaction(async move |tx| Ok(DailyHealth::upsert(tx, &mut days).await?))
        .await
        .unwrap();
}

#[tokio::test]
async fn upserts_the_days_and_tells_where_to_resume() {
    let db = test_db().await;

    upsert(
        &db,
        vec![day("2026-12-20", 100, false), day("2026-12-21", 200, true)],
    )
    .await;
    let oldest_pending = db
        .run_in_connection(async |conn| Ok(DailyHealth::oldest_pending(conn).await?))
        .await
        .unwrap();
    assert_eq!(oldest_pending, Some(midnight("2026-12-21")));

    // The pending day downloaded again once it's over
    upsert(
        &db,
        vec![day("2026-12-21", 8256, false), day("2026-12-22", 50, true)],
    )
    .await;

    let (stored, last, oldest_pending) = db
        .run_in_connection(async |conn| {
            Ok((
                DailyHealth::get_by_range(conn, None).await?,
                DailyHealth::last_date(conn).await?,
                DailyHealth::oldest_pending(conn).await?,
            ))
        })
        .await
        .unwrap();
    assert_eq!(
        stored,
        vec![
            day("2026-12-22", 50, true),
            day("2026-12-21", 8256, false),
            day("2026-12-20", 100, false),
        ]
    );
    assert_eq!(last, Some(midnight("2026-12-22")));
    assert_eq!(oldest_pending, Some(midnight("2026-12-22")));
}

#[test]
fn downloads_what_is_missing_and_at_least_the_last_week() {
    let date = |day: &str| NaiveDate::parse_from_str(day, "%Y-%m-%d").unwrap();
    let first = |pending: Option<&str>, last: Option<&str>| {
        first_day_to_fetch(pending.map(date), last.map(date), date("2026-12-24"))
    };
    let week = Some(date("2026-12-18"));

    // Synced today or yesterday
    assert_eq!(first(Some("2026-12-24"), Some("2026-12-24")), week);
    assert_eq!(first(None, Some("2026-12-23")), week);
    // Not synced for longer than a week
    assert_eq!(
        first(Some("2026-12-10"), Some("2026-12-10")),
        Some(date("2026-12-10"))
    );
    assert_eq!(first(None, Some("2026-12-10")), Some(date("2026-12-11")));
    // The whole history
    assert_eq!(first(None, None), None);
}

#[tokio::test]
async fn keeps_the_battery_levels_connect_no_longer_has() {
    let db = test_db().await;
    let with_battery = |day: DailyHealth, at_wake, latest| DailyHealth {
        body_battery_at_wake: at_wake,
        body_battery_latest: latest,
        ..day
    };
    let old = || day("2026-12-20", 100, false);
    let recent = || day("2026-12-21", 200, false);
    store_health(
        &db,
        Ok(vec![
            with_battery(old(), Some(70), None),
            with_battery(recent(), Some(60), Some(30)),
        ]),
    )
    .await
    .unwrap();
    store_health(
        &db,
        Ok(vec![old(), with_battery(recent(), Some(61), Some(20))]),
    )
    .await
    .unwrap();

    let stored = db
        .run_in_connection(async |conn| Ok(DailyHealth::get_by_range(conn, None).await?))
        .await
        .unwrap();
    assert_eq!(
        stored,
        vec![
            with_battery(recent(), Some(61), Some(20)),
            with_battery(old(), Some(70), None),
        ]
    );
}

#[tokio::test]
async fn a_download_keeps_the_macros_entered() {
    let db = test_db().await;
    let set = async |date: u32| {
        db.run_in_connection(async move |conn| {
            Ok(DailyHealth::set_macros(conn, date, Some(160), None, Some(0)).await?)
        })
        .await
        .unwrap()
    };
    upsert(&db, vec![day("2026-12-20", 100, true)]).await;
    assert!(set(midnight("2026-12-20")).await);
    // A day not stored
    assert!(!set(midnight("2026-12-21")).await);

    store_health(&db, Ok(vec![day("2026-12-20", 8256, false)]))
        .await
        .unwrap();
    let stored = db
        .run_in_connection(async |conn| Ok(DailyHealth::get_by_range(conn, None).await?))
        .await
        .unwrap();
    assert_eq!(
        stored,
        vec![DailyHealth {
            protein: Some(160),
            fat: Some(0),
            ..day("2026-12-20", 8256, false)
        }]
    );
}

#[test]
fn takes_the_macros_of_the_food_log() {
    let macros = |content: &str| {
        let log = format!(r#"{{"mealDate":"2026-12-21","dailyNutritionContent":{content}}}"#);
        let log: NutritionLog = serde_json::from_str(&log).unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let day = merge_daily_health(&[], &[], &[], &[], &[log], today).remove(0);
        (day.protein, day.carbs, day.fat, day.macros_logged)
    };

    assert_eq!(
        macros(r#"{"calories":2848,"carbs":261,"fat":78,"protein":103}"#),
        (Some(103), Some(261), Some(78), true)
    );
    // From MyFitnessPal
    assert_eq!(macros(r#"{"calories":3086}"#), (None, None, None, false));
}

#[tokio::test]
async fn the_macros_logged_in_connect_replace_those_entered_and_cannot_be_changed() {
    let db = test_db().await;
    let set = async |protein: u16| {
        let date = midnight("2026-12-20");
        db.run_in_connection(async move |conn| {
            Ok(DailyHealth::set_macros(conn, date, Some(protein), None, None).await?)
        })
        .await
        .unwrap()
    };
    let stored = async || {
        db.run_in_connection(async |conn| Ok(DailyHealth::get_by_range(conn, None).await?))
            .await
            .unwrap()
            .remove(0)
    };
    let logged = DailyHealth {
        protein: Some(103),
        carbs: Some(261),
        fat: Some(78),
        macros_logged: true,
        ..day("2026-12-20", 100, false)
    };

    upsert(&db, vec![day("2026-12-20", 100, true)]).await;
    assert!(set(160).await);
    store_health(&db, Ok(vec![logged.clone()])).await.unwrap();
    assert!(!set(160).await);
    assert_eq!(stored().await, logged);

    // No longer logged in Connect: kept, but editable
    store_health(&db, Ok(vec![day("2026-12-20", 100, false)]))
        .await
        .unwrap();
    assert_eq!(
        stored().await,
        DailyHealth {
            macros_logged: false,
            ..logged
        }
    );
    assert!(set(160).await);
}
