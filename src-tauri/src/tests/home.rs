use std::collections::BTreeMap;

use chrono::{Datelike, Days, Local, TimeZone};

use crate::{
    dao::{
        activities::step::{ActivityStep, RecordFlags},
        workouts::step::StepType,
    },
    dto::activities::{MuscleSets, MuscleWorkedBy},
    logic::activities::helpers::queries::{heatmap_data, muscle_sets},
    tests::common,
};

/// Builds a timestamp for `days_ago` days before today, anchored at local noon so the
/// resulting instant never lands on a different calendar day due to DST shifts.
fn timestamp_days_ago(days_ago: u64) -> u32 {
    let date = Local::now()
        .date_naive()
        .checked_sub_days(Days::new(days_ago))
        .unwrap();
    let noon = date.and_hms_opt(12, 0, 0).unwrap();
    Local
        .from_local_datetime(&noon)
        .earliest()
        .unwrap()
        .timestamp() as u32
}

#[tokio::test]
async fn heatmap_totals_record_flags_and_counts_match_inserted_activities() {
    let db = common::test_db().await;

    // 20 activities spread over the last year, far enough apart that each lands on its
    // own calendar day (no two activities share a month/day cell).
    let days_ago: Vec<u64> = (0..20).map(|i| 5 + i * 17).collect();
    assert!(days_ago.iter().all(|&d| d < 365));

    // A subset of those activities also set a personal record.
    let record_indices: [usize; 6] = [1, 4, 7, 10, 13, 17];
    // Others set one beaten since.
    let beaten_indices: [usize; 3] = [2, 5, 11];

    let tx_days_ago = days_ago.clone();
    db.run_in_transaction(async move |tx| {
        for (i, &days) in tx_days_ago.iter().enumerate() {
            let date = timestamp_days_ago(days);
            let mut activity = common::activity(date);
            activity.training_load = 40.25 + (i as f32) * 7.0;

            let current = record_indices.contains(&i);
            if current || beaten_indices.contains(&i) {
                let mut set = common::set(date, 0, (0, i as u16), 5, 100.0 + i as f32);
                set.pr = current;
                set.was_pr = true;
                activity.steps = vec![set];
            }

            common::insert_activity(tx, activity).await;
        }
        Ok(())
    })
    .await
    .unwrap();

    let heatmap = heatmap_data(&db).await.unwrap();

    for (i, &days) in days_ago.iter().enumerate() {
        let date = Local::now()
            .date_naive()
            .checked_sub_days(Days::new(days))
            .unwrap();
        let cell = &heatmap[date.month0() as usize][date.day0() as usize];

        let expected_load = 40.25 + (i as f32) * 7.0;
        let expected_record = record_indices.contains(&i);

        assert_eq!(
            cell.0, expected_load,
            "activity {i} ({date}) training load mismatch"
        );
        assert_eq!(
            cell.1,
            if expected_record { 1 } else { 0 },
            "activity {i} ({date}) record count mismatch"
        );
        assert_eq!(cell.2, 1, "activity {i} ({date}) activity count mismatch");
        assert_eq!(
            cell.3,
            u16::from(beaten_indices.contains(&i)),
            "activity {i} ({date}) beaten record count mismatch"
        );
    }
}

#[tokio::test]
async fn activity_set_flags_report_sets_and_records_per_activity() {
    let db = common::test_db().await;

    db.run_in_transaction(async move |tx| {
        // No sets at all.
        common::insert_activity(tx, common::activity(1_000)).await;

        // Sets, none of them a record.
        let mut plain = common::activity(2_000);
        plain.steps = vec![common::set(2_000, 0, (0, 1), 5, 50.0)];
        common::insert_activity(tx, plain).await;

        // Sets, one of them a record already beaten.
        let mut beaten = common::activity(2_200);
        let mut past = common::set(2_200, 1, (0, 2), 5, 55.0);
        past.was_pr = true;
        beaten.steps = vec![common::set(2_200, 0, (0, 1), 5, 40.0), past];
        common::insert_activity(tx, beaten).await;

        // Sets, one of them a record.
        let mut record = common::activity(3_000);
        let mut pr = common::set(3_000, 1, (0, 2), 5, 60.0);
        pr.pr = true;
        pr.was_pr = true;
        record.steps = vec![common::set(3_000, 0, (0, 1), 5, 40.0), pr];
        common::insert_activity(tx, record).await;

        Ok(())
    })
    .await
    .unwrap();

    let none = RecordFlags::default();
    let beaten = RecordFlags {
        current: false,
        past: true,
    };
    let current = RecordFlags {
        current: true,
        past: true,
    };

    let all = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStep::get_set_flags(conn, None, None).await?)
        })
        .await
        .unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all.get(&2_000), Some(&none));
    assert_eq!(all.get(&2_200), Some(&beaten));
    assert_eq!(all.get(&3_000), Some(&current));
    assert!(!all.contains_key(&1_000));

    let recent = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStep::get_set_flags(conn, Some(2_500), None).await?)
        })
        .await
        .unwrap();
    assert_eq!(recent.len(), 1);
    assert_eq!(recent.get(&3_000), Some(&current));

    let bounded = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStep::get_set_flags(conn, Some(2_500), Some(3_500)).await?)
        })
        .await
        .unwrap();
    assert_eq!(bounded.len(), 1);
    assert_eq!(bounded.get(&3_000), Some(&current));

    let upto = db
        .run_in_connection(async move |conn| {
            Ok(ActivityStep::get_set_flags(conn, None, Some(2_500)).await?)
        })
        .await
        .unwrap();
    assert_eq!(upto.len(), 2);
    assert_eq!(upto.get(&2_000), Some(&none));
    assert_eq!(upto.get(&2_200), Some(&beaten));
}

#[tokio::test]
async fn muscle_sets_count_primary_and_secondary_sets_since_the_given_date() {
    let db = common::test_db().await;

    db.run_in_transaction(async move |tx| {
        // Before `since`: left out
        let mut old = common::activity(1_000);
        old.steps = vec![common::set(1_000, 0, (0, 1), 5, 50.0)];
        common::insert_activity(tx, old).await;

        // Bench press (chest primary; deltoids and triceps secondary) twice, close-grip bench
        // press (chest and triceps primary; deltoids secondary) once and a warm-up
        let mut recent = common::activity(3_000);
        let mut warmup = common::set(3_000, 3, (0, 1), 10, 20.0);
        warmup.kind = StepType::Warmup;
        recent.steps = vec![
            common::set(3_000, 0, (0, 1), 5, 60.0),
            common::set(3_000, 1, (0, 1), 5, 60.0),
            common::set(3_000, 2, (0, 4), 8, 40.0),
            warmup,
        ];
        common::insert_activity(tx, recent).await;
        Ok(())
    })
    .await
    .unwrap();

    let mut sets = muscle_sets(&db, 2_000).await.unwrap();
    for muscle in sets.values_mut() {
        muscle.exercises.sort_by_key(|e| e.ex_id);
    }
    let worked_by = |id, is_primary| MuscleWorkedBy {
        ex_cat: 0,
        ex_id: id,
        is_primary,
    };
    let expected: BTreeMap<String, MuscleSets> = [
        ("chest", 3, 0, [worked_by(1, true), worked_by(4, true)]),
        ("deltoids", 0, 3, [worked_by(1, false), worked_by(4, false)]),
        ("triceps", 1, 2, [worked_by(1, false), worked_by(4, true)]),
    ]
    .into_iter()
    .map(|(muscle, primary, secondary, exercises)| {
        (
            muscle.to_string(),
            MuscleSets {
                primary,
                secondary,
                weeks: 1,
                exercises: exercises.to_vec(),
            },
        )
    })
    .collect();
    assert_eq!(sets, expected);

    assert!(muscle_sets(&db, 4_000).await.unwrap().is_empty());
}

#[tokio::test]
async fn muscle_sets_leave_out_activities_hidden_from_the_stats() {
    let db = common::test_db().await;

    db.run_in_transaction(async move |tx| {
        let mut counted = common::activity(3_000);
        counted.steps = vec![common::set(3_000, 0, (0, 1), 5, 60.0)];
        common::insert_activity(tx, counted).await;

        let mut hidden = common::activity(4_000);
        hidden.hide_stats = true;
        hidden.steps = vec![
            common::set(4_000, 0, (0, 1), 5, 60.0),
            common::set(4_000, 1, (0, 1), 5, 60.0),
        ];
        common::insert_activity(tx, hidden).await;
        Ok(())
    })
    .await
    .unwrap();

    let sets = muscle_sets(&db, 2_000).await.unwrap();
    assert_eq!(
        sets["chest"],
        MuscleSets {
            primary: 1,
            secondary: 0,
            weeks: 1,
            exercises: vec![MuscleWorkedBy {
                ex_cat: 0,
                ex_id: 1,
                is_primary: true,
            }],
        }
    );
}

#[tokio::test]
async fn muscle_sets_count_the_weeks_since_the_given_date_in_which_each_muscle_was_worked() {
    const DAY: u32 = 24 * 60 * 60;
    let db = common::test_db().await;

    db.run_in_transaction(async move |tx| {
        // Bench press twice in the first week and once in the third; close-grip bench press only
        // in the third
        for (date, exercise) in [
            (DAY, (0, 1)),
            (5 * DAY, (0, 1)),
            (15 * DAY, (0, 1)),
            (16 * DAY, (0, 4)),
        ] {
            let mut activity = common::activity(date);
            activity.steps = vec![common::set(date, 0, exercise, 5, 60.0)];
            common::insert_activity(tx, activity).await;
        }
        Ok(())
    })
    .await
    .unwrap();

    let sets = muscle_sets(&db, 0).await.unwrap();
    assert_eq!(sets["chest"].weeks, 2);
    assert_eq!(sets["chest"].primary, 4);
    assert_eq!(sets["triceps"].weeks, 2);
    assert_eq!(sets["triceps"].primary, 1);
}
