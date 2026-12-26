use std::fs;

use crate::{
    dao::{
        activities::{
            Activity,
            data::{ActivityData, HrZones},
            step::ActivityStep,
        },
        workouts::step::StepType,
    },
    fit::parser::{FitParser, errors::ParseFitFileError},
    tests::common::{STRENGTH_SPORT, STRENGTH_SUB_SPORT},
};

#[test]
fn missing_file_fails_to_open() {
    let res = FitParser::from_file("/nonexistent/path/activity.fit");
    assert!(matches!(res, Err(ParseFitFileError::FileOpening(..))));
}

#[test]
fn garbage_file_fails_to_parse() {
    let path = std::env::temp_dir().join(format!("gtrs-test-garbage-{}.fit", std::process::id()));
    fs::write(
        &path,
        b"this is definitely not a FIT file, just some random bytes",
    )
    .unwrap();

    let res = FitParser::from_file(&path).and_then(Activity::try_from);
    let _ = fs::remove_file(&path);

    assert!(matches!(res, Err(ParseFitFileError::FileReading(..))));
}

// Fixtures are real Garmin recordings anonymized with `scripts/anonymize_fit.py`: GPS tracks were
// moved to Oslo, Buenos Aires and Kyoto respectively. `indoor_biking` was re-encoded with rustyfit
// from a JSON dump of the original recording, as the original file was no longer available.
// `strength_free` is `strength_1` re-encoded the same way as a free session: without its workout
// and workout steps, the sets pointing to no step and the second one of an unrecognized exercise.
// `strength_swapped` is `strength_1` with its first set changed on the device to the exercise of the
// second one, and its fourth one only knowing the category of its planned exercise.

/// Walking sport/sub-sport pair, as recorded by the device.
const WALKING_SPORT: u8 = 11;
const WALKING_SUB_SPORT: u8 = 0;

/// Indoor cycling sport/sub-sport pair, as recorded by the device.
const CYCLING_SPORT: u8 = 2;
const INDOOR_CYCLING_SUB_SPORT: u8 = 6;

fn parse_fixture(name: &str) -> Activity {
    let path = format!(
        "{}/src/tests/fixtures/{name}.fit",
        env!("CARGO_MANIFEST_DIR")
    );
    FitParser::from_file(&path)
        .and_then(Activity::try_from)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

struct Expected {
    fixture: &'static str,
    date: u32,
    name: &'static str,
    total_elapsed_time: u32,
    timer_time: u32,
    active_time: u32,
    active_calories: u16,
    training_load: f32,
    sets: usize,
    records: usize,
}

const STRENGTH: [Expected; 6] = [
    Expected {
        fixture: "strength_1",
        date: 1781167080,
        name: "3 - Pierna",
        total_elapsed_time: 3230,
        timer_time: 3230,
        active_time: 2012,
        active_calories: 272,
        training_load: 62.12,
        sets: 33,
        records: 1377,
    },
    Expected {
        fixture: "strength_2",
        date: 1781254355,
        name: "4 - Torso",
        total_elapsed_time: 4207,
        timer_time: 2633,
        active_time: 1769,
        active_calories: 252,
        training_load: 73.05,
        sets: 39,
        records: 1339,
    },
    Expected {
        fixture: "strength_3",
        date: 1781511466,
        name: "1 - Pierna",
        total_elapsed_time: 3179,
        timer_time: 3049,
        active_time: 1958,
        active_calories: 248,
        training_load: 64.51,
        sets: 33,
        records: 1631,
    },
    Expected {
        fixture: "strength_4",
        date: 1781682701,
        name: "2 - Torso",
        total_elapsed_time: 3269,
        timer_time: 2631,
        active_time: 1614,
        active_calories: 246,
        training_load: 59.35,
        sets: 33,
        records: 1313,
    },
    Expected {
        fixture: "strength_5",
        date: 1781769160,
        name: "3 - Pierna",
        total_elapsed_time: 3806,
        timer_time: 3755,
        active_time: 2538,
        active_calories: 293,
        training_load: 76.29,
        sets: 33,
        records: 1848,
    },
    Expected {
        fixture: "strength_6",
        date: 1788160480,
        name: "1 - Pierna",
        total_elapsed_time: 2604,
        timer_time: 2604,
        active_time: 1386,
        active_calories: 245,
        training_load: 81.55,
        sets: 33,
        records: 1373,
    },
];

const WALKS: [(Expected, (f64, f64), f64, usize); 3] = [
    (
        Expected {
            fixture: "walk_oslo",
            date: 1786981687,
            name: "",
            total_elapsed_time: 4005,
            timer_time: 4005,
            active_time: 0,
            active_calories: 159,
            training_load: 6.36,
            sets: 0,
            records: 693,
        },
        (59.9139, 10.7522),
        2638.05,
        0,
    ),
    (
        Expected {
            fixture: "walk_buenos_aires",
            date: 1788893128,
            name: "",
            total_elapsed_time: 836,
            timer_time: 836,
            active_time: 0,
            active_calories: 70,
            training_load: 17.87,
            sets: 0,
            records: 184,
        },
        (-34.6037, -58.3816),
        1189.13,
        1,
    ),
    (
        Expected {
            fixture: "walk_kyoto",
            date: 1789621646,
            name: "",
            total_elapsed_time: 7242,
            timer_time: 7242,
            active_time: 0,
            active_calories: 169,
            training_load: 5.17,
            sets: 0,
            records: 1249,
        },
        (35.0116, 135.7681),
        3147.47,
        3,
    ),
];

fn assert_activity(activity: &Activity, expected: &Expected, sport: (u8, u8)) {
    let ctx = expected.fixture;
    assert_eq!(activity.date, expected.date, "{ctx}");
    assert_eq!(activity.name, expected.name, "{ctx}");
    assert_eq!(
        activity.total_elapsed_time, expected.total_elapsed_time,
        "{ctx}"
    );
    assert_eq!(activity.timer_time, expected.timer_time, "{ctx}");
    assert_eq!(activity.active_time, expected.active_time, "{ctx}");
    assert_eq!(activity.active_calories, expected.active_calories, "{ctx}");
    assert!(activity.metabolic_calories.is_some(), "{ctx}");
    // Garmin scales the load by 65536: compared to two decimals
    assert!(
        (activity.training_load - expected.training_load).abs() < 0.005,
        "{ctx}: training load {}",
        activity.training_load
    );
    assert_eq!((activity.sport, activity.sub_sport), sport, "{ctx}");
    assert_eq!(activity.steps.len(), expected.sets, "{ctx}");

    let additional_data = activity.data.as_ref().expect(ctx);
    assert_eq!(additional_data.activity, expected.date, "{ctx}");
    assert_eq!(
        additional_data.heart_rates.as_ref().map(Vec::len),
        Some(expected.records),
        "{ctx}"
    );
}

#[test]
fn parses_strength_activities() {
    for expected in &STRENGTH {
        let activity = parse_fixture(expected.fixture);
        assert_activity(&activity, expected, (STRENGTH_SPORT, STRENGTH_SUB_SPORT));

        // Only stored workouts have an id, set when the activity is stored
        assert_eq!(activity.workout, None);
        assert_eq!(activity.name, expected.name, "{}", expected.fixture);
        assert!(activity.laps.is_empty(), "{}", expected.fixture);

        let workout = activity.workout_obj.as_ref().unwrap();
        assert_eq!(workout.name, expected.name, "{}", expected.fixture);
        assert!(!workout.steps.is_empty(), "{}", expected.fixture);
        for (idx, step) in workout.steps.iter().enumerate() {
            assert_eq!(step.workout, 0, "{}", expected.fixture);
            assert_eq!(step.idx as usize, idx, "{}", expected.fixture);
            if let Some(begin) = step.begin_idx {
                assert!(begin < step.idx, "{}", expected.fixture);
            }
        }

        for (idx, set) in activity.steps.iter().enumerate() {
            assert_eq!(set.activity, expected.date);
            assert_eq!(set.idx as usize, idx);
            assert_eq!(set.exercise.is_some(), set.ex_cat.is_some());
            if set.kind == StepType::Rest {
                assert!(set.ex_cat.is_none());
            }
            if set.kind == StepType::Exercise {
                assert!(set.ex_cat.is_some());
            }
        }

        let additional_data = activity.data.unwrap();
        assert!(
            additional_data.coordinates.is_none(),
            "{}",
            expected.fixture
        );
        assert!(additional_data.speeds.is_none(), "{}", expected.fixture);
        assert_eq!(activity.distance, Some(0.0));
    }
}

#[test]
fn parses_strength_sets_in_order() {
    let activity = parse_fixture("strength_1");
    let sets: Vec<_> = activity
        .steps
        .iter()
        .take(4)
        .map(|s| (s.ex_cat, s.ex_id, s.reps, s.weight))
        .collect();

    assert_eq!(
        sets,
        [
            (Some(8), Some(0), Some(10), Some(700)),
            (Some(17), Some(27), Some(20), Some(360)),
            (None, None, None, None),
            (Some(8), Some(0), Some(8), Some(700))
        ]
    );
}

#[test]
fn parses_the_time_of_each_record_and_set_from_the_activity_start() {
    let activity = parse_fixture("strength_1");
    let data = activity.data.as_ref().unwrap();
    let times = data.get_record_times().unwrap();

    assert_eq!(times.len(), data.get_heart_rates().unwrap().len());
    assert_eq!((times[0], times[times.len() - 1]), (0, 3231));
    assert!(times.is_sorted());

    let starts: Vec<_> = activity
        .steps
        .iter()
        .take(4)
        .map(|s| s.start_offset)
        .collect();
    assert_eq!(starts, [Some(0), Some(83), Some(147), Some(267)]);
}

#[test]
fn parses_the_start_and_timer_time_before_each_lap() {
    let activity = parse_fixture("walk_kyoto");
    let laps: Vec<_> = activity
        .laps
        .iter()
        .map(|l| (l.start_offset, l.timer_offset))
        .collect();

    assert_eq!(
        laps,
        [
            (Some(1549), Some(1549)),
            (Some(4816), Some(4815)),
            (Some(7019), Some(7018))
        ]
    );
}

#[test]
fn parses_free_strength_sets_from_the_sets_themselves() {
    let activity = parse_fixture("strength_free");
    assert!(activity.workout_obj.is_none());
    let sets: Vec<_> = activity
        .steps
        .iter()
        .take(4)
        .map(|s| (s.kind.clone(), s.ex_cat, s.ex_id, s.reps, s.weight))
        .collect();

    assert_eq!(
        sets,
        [
            (StepType::Exercise, Some(8), Some(0), Some(10), Some(700)),
            // Still a done set, with no exercise to pick it from
            (StepType::Exercise, None, None, Some(20), Some(360)),
            (StepType::Rest, None, None, None, None),
            (StepType::Exercise, Some(8), Some(0), Some(8), Some(700))
        ]
    );
}

#[test]
fn parses_the_session_heart_rate_zones_and_training_effect() {
    let activity = parse_fixture("strength_1");

    assert_eq!(
        activity.data.as_ref().and_then(ActivityData::get_hr_zones),
        Some(HrZones {
            boundaries: vec![95, 113, 132, 151, 170, 189],
            // Zone 1 also holds the time below it, none here
            times: vec![245, 1529, 1292, 148, 0],
        })
    );
    assert_eq!(activity.aerobic_effect, Some(3.1));
    assert_eq!(activity.anaerobic_effect, Some(1.6));
}

#[test]
fn parses_the_body_battery() {
    let levels = |fixture| {
        let activity = parse_fixture(fixture);
        (activity.body_battery_start, activity.body_battery_end)
    };

    assert_eq!(levels("strength_1"), (Some(43), Some(33)));
    // It reached the minimum along the way
    assert_eq!(levels("strength_3"), (Some(9), Some(5)));
    // At the minimum all along
    assert_eq!(levels("walk_buenos_aires"), (None, None));
    // Not recorded by the device
    assert_eq!(levels("indoor_biking"), (None, None));
}

#[test]
fn parses_the_exercise_done_over_the_planned_one() {
    let planned = parse_fixture("strength_1");
    let activity = parse_fixture("strength_swapped");
    let summary = |s: &ActivityStep| (s.ex_cat, s.ex_id, s.reps_ref, s.weight_ref);

    // Without the targets of the planned exercise, which was another one
    assert_eq!(
        summary(&activity.steps[0]),
        (Some(17), Some(27), None, None)
    );
    assert_eq!(summary(&activity.steps[3]), summary(&planned.steps[3]));
}

#[test]
fn parses_strength_sets_with_fractional_weight() {
    let activity = parse_fixture("strength_2");
    let last = activity
        .steps
        .iter()
        .rfind(|s| s.kind != StepType::Rest)
        .unwrap();

    assert_eq!(
        (last.ex_cat, last.ex_id, last.reps, last.weight),
        (Some(37), Some(32), Some(15), Some(135))
    );
}

#[test]
fn parses_walk_activities() {
    for (expected, city, distance, laps) in &WALKS {
        let ctx = expected.fixture;
        let activity = parse_fixture(ctx);
        assert_activity(&activity, expected, (WALKING_SPORT, WALKING_SUB_SPORT));

        assert!(activity.workout.is_none(), "{ctx}");
        assert!(activity.workout_obj.is_none(), "{ctx}");

        // The first lap is dropped by the parser
        assert_eq!(activity.laps.len(), *laps, "{ctx}");
        for (idx, lap) in activity.laps.iter().enumerate() {
            assert_eq!(lap.activity, expected.date);
            assert_eq!(lap.idx as usize, idx);
            let lat = lap.start_latitude.unwrap() as f64 * ActivityData::SEMICIRCLE_TO_DEGREES;
            let lon = lap.start_longitude.unwrap() as f64 * ActivityData::SEMICIRCLE_TO_DEGREES;
            assert!(
                (lat - city.0).abs() < 0.1 && (lon - city.1).abs() < 0.1,
                "{ctx}: lap at {lat},{lon}"
            );
        }

        let additional_data = activity.data.unwrap();
        assert_eq!(activity.distance, Some(*distance), "{ctx}");
        assert_eq!(
            additional_data.get_speeds().map(|v| v.len()),
            Some(expected.records),
            "{ctx}"
        );

        let coords = additional_data.get_coordinates_degrees().unwrap();
        assert_eq!(coords.len(), expected.records, "{ctx}");

        // The track starts exactly on the city it was moved to and stays around it
        let (first_lat, first_lon) = coords.iter().flatten().next().copied().unwrap();
        assert!(
            (first_lat - city.0).abs() < 1e-6 && (first_lon - city.1).abs() < 1e-6,
            "{ctx}"
        );
        for (lat, lon) in coords.iter().flatten() {
            assert!(
                (lat - city.0).abs() < 0.1 && (lon - city.1).abs() < 0.1,
                "{ctx}: point at {lat},{lon}"
            );
        }
    }
}

#[test]
fn parses_indoor_biking_activity() {
    let expected = Expected {
        fixture: "indoor_biking",
        date: 1703262819,
        name: "",
        total_elapsed_time: 4180,
        timer_time: 3769,
        active_time: 0,
        active_calories: 313,
        training_load: 51.09,
        sets: 0,
        records: 3773,
    };
    let ctx = expected.fixture;
    let activity = parse_fixture(ctx);
    assert_activity(
        &activity,
        &expected,
        (CYCLING_SPORT, INDOOR_CYCLING_SUB_SPORT),
    );

    assert!(activity.workout.is_none(), "{ctx}");
    assert!(activity.workout_obj.is_none(), "{ctx}");
    assert!(activity.laps.is_empty(), "{ctx}");

    // Distance and speed come from the speed sensor, but there is no GPS nor barometer data
    let additional_data = activity.data.unwrap();
    assert_eq!(activity.distance, Some(19731.78), "{ctx}");
    let speeds = additional_data.get_speeds().unwrap();
    assert_eq!(speeds.len(), expected.records, "{ctx}");
    assert_eq!(speeds.iter().flatten().count(), 3739, "{ctx}");
    assert!(additional_data.coordinates.is_none(), "{ctx}");
}
