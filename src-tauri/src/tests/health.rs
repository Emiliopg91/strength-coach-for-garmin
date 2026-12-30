use chrono::NaiveDate;
use rusqlite_orm::database::DatabasePool;

use crate::{
    dao::body::health::Health,
    garmin::connect::{
        body::health::merge_health,
        client::{BodyBatteryReport, DailySummaries, HrvSummaries, SleepSummary},
    },
    logic::garmin::helpers::connect::health::{
        REFRESHED_DAYS, SYNCED_DAYS, first_day_to_fetch, store_health,
    },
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
    let days = merge_health(
        &summaries.data,
        &sleeps,
        &hrvs.hrv_summaries,
        &batteries,
        today,
    );

    assert_eq!(
        days,
        vec![
            Health {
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
                pending: false,
            },
            // Today, still without data, with a negative stress meaning not enough of it
            Health {
                date: midnight("2026-12-22"),
                pending: true,
                ..Default::default()
            },
        ]
    );
}

fn day(date: &str, steps: u32, pending: bool) -> Health {
    Health {
        date: midnight(date),
        steps: Some(steps),
        pending,
        ..Default::default()
    }
}

async fn upsert(db: &DatabasePool, mut days: Vec<Health>) {
    db.run_in_transaction(async move |tx| Ok(Health::upsert(tx, &mut days).await?))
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
        .run_in_connection(async |conn| Ok(Health::oldest_pending(conn).await?))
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
                Health::get_by_range(conn, None).await?,
                Health::last_date(conn).await?,
                Health::oldest_pending(conn).await?,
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
fn downloads_what_is_missing_and_at_least_the_latest_days() {
    let date = |day: &str| NaiveDate::parse_from_str(day, "%Y-%m-%d").unwrap();
    let first = |pending: Option<&str>, last: Option<&str>| {
        first_day_to_fetch(
            pending.map(date),
            last.map(date),
            date("2026-12-24"),
            SYNCED_DAYS,
        )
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

    // In the background, only today and what lacks final data
    let refresh = |pending: &str| {
        let day = Some(date(pending));
        first_day_to_fetch(day, day, date("2026-12-24"), REFRESHED_DAYS)
    };
    assert_eq!(refresh("2026-12-24"), Some(date("2026-12-24")));
    assert_eq!(refresh("2026-12-23"), Some(date("2026-12-23")));
}

#[tokio::test]
async fn keeps_the_battery_levels_connect_no_longer_has() {
    let db = test_db().await;
    let with_battery = |day: Health, at_wake, latest| Health {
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
        .run_in_connection(async |conn| Ok(Health::get_by_range(conn, None).await?))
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
