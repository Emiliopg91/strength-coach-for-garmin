use std::time::{Duration, Instant};

use crate::logic::workouts::helpers::plates::{
    Ballast, Bar, BarKind, Inventory, Loading, Plate, PlateError, plate_notes, plate_plan,
};
use crate::utils::weight::from_kg;

const STRAIGHT: usize = 0;
const EZ: usize = 1;
const DUMBBELL: usize = 2;

/// Hundredths of a kg, in which the equipment weighs.
fn hundredths(kg: f32) -> u16 {
    (kg * 100.0).round() as u16
}

fn plates(plates: &[(f32, u8)]) -> Vec<Plate> {
    plates
        .iter()
        .map(|&(weight, count)| Plate {
            weight: hundredths(weight),
            count,
        })
        .collect()
}

fn home_gym() -> Inventory {
    let bar = |kind, weight, count| Bar {
        kind,
        weight: hundredths(weight),
        weights: Vec::new(),
        count,
    };
    Inventory {
        bars: vec![
            bar(BarKind::Barbell, 6.0, 1),
            bar(BarKind::Barbell, 6.0, 1),
            bar(BarKind::Dumbbell, 2.0, 3),
        ],
        plates: plates(&[(1.0, 10), (2.0, 8), (5.0, 4), (10.0, 4), (20.0, 2)]),
    }
}

fn barbell(bar: usize, weight: f32) -> Loading {
    Loading {
        weight: from_kg(weight),
        bar,
        bars: 1,
        ballast: None,
    }
}

fn with_vest(weight: f32) -> Loading {
    Loading {
        ballast: Some(Ballast {
            name: "vest".to_string(),
            weight: hundredths(20.0),
        }),
        ..barbell(STRAIGHT, weight)
    }
}

/// One dumbbell of `weight`.
fn dumbbell(weight: f32) -> Loading {
    barbell(DUMBBELL, weight)
}

/// Two dumbbells of `weight` in total.
fn pair(weight: f32) -> Loading {
    Loading {
        bars: 2,
        ..dumbbell(weight)
    }
}

fn notes(supersets: &[Vec<Loading>]) -> Vec<Vec<String>> {
    plate_notes(&home_gym(), supersets)
        .into_iter()
        .map(|notes| notes.unwrap())
        .collect()
}

fn error(superset: Vec<Loading>) -> PlateError {
    plate_notes(&home_gym(), &[superset]).remove(0).unwrap_err()
}

#[test]
fn full_body_a() {
    assert_eq!(
        notes(&[
            vec![with_vest(88.0), with_vest(88.0)],
            vec![barbell(STRAIGHT, 70.0), dumbbell(31.0)],
            vec![pair(44.0), with_vest(88.0)],
            vec![dumbbell(18.0), dumbbell(17.0)],
        ]),
        [
            [
                "vest + (1+10+20)---(20+10+1)",
                "vest + (1+10+20)---(20+10+1)"
            ],
            ["(2+10+20)---(20+10+2)", "(2+2+10)---(10+5)"],
            ["(10)---(5+5) (10)---(5+5)", "vest + (1+10+20)---(20+10+1)"],
            ["(1+2+5)---(5+2+1)", "(2+5)---(5+2+1)"],
        ]
    );
}

#[test]
fn full_body_b() {
    assert_eq!(
        notes(&[
            vec![barbell(STRAIGHT, 78.0)],
            vec![pair(32.0), barbell(EZ, 22.0)],
            vec![pair(48.0)],
            vec![barbell(STRAIGHT, 78.0), dumbbell(15.0)],
            vec![dumbbell(14.0)],
        ]),
        [
            vec!["(1+5+10+20)---(20+10+5+1)"],
            vec![
                "(1+1+5)---(5+1+1) (1+1+5)---(5+1+1)",
                "(2+2+2+2)---(2+2+2+2)"
            ],
            vec!["(1+10)---(10+1) (1+10)---(10+1)"],
            vec!["(1+5+10+20)---(20+10+5+1)", "(1+5)---(5+2)"],
            vec!["(1+5)---(5+1)"],
        ]
    );
}

#[test]
fn full_body_c() {
    assert_eq!(
        notes(&[
            vec![with_vest(88.0), with_vest(88.0)],
            vec![barbell(STRAIGHT, 70.0), barbell(EZ, 34.0)],
            vec![pair(44.0), dumbbell(15.0)],
            vec![dumbbell(31.0)],
            vec![],
        ]),
        [
            vec![
                "vest + (1+10+20)---(20+10+1)",
                "vest + (1+10+20)---(20+10+1)"
            ],
            vec!["(2+10+20)---(20+10+2)", "(2+2+10)---(10+2+2)"],
            vec!["(10)---(10) (10)---(10)", "(1+5)---(5+2)"],
            vec!["(2+2+10)---(10+5)"],
            vec![],
        ]
    );
}

#[test]
fn exercises_with_the_same_load_share_the_dumbbells() {
    // Four dumbbells if not shared, one more than there are
    assert_eq!(
        notes(&[vec![pair(44.0), pair(44.0), dumbbell(22.0)]]),
        [[
            "(10)---(10) (10)---(10)",
            "(10)---(10) (10)---(10)",
            "(10)---(10)"
        ]]
    );
}

#[test]
fn a_bar_without_plates_is_noted_as_empty() {
    assert_eq!(notes(&[vec![barbell(EZ, 6.0)]]), [["(0)---(0)"]]);
}

#[test]
fn fractional_plates_are_noted_with_decimals() {
    let mut gym = home_gym();
    gym.plates = plates(&[(1.2, 2), (2.5, 2)]);
    assert_eq!(
        plate_notes(&gym, &[vec![barbell(STRAIGHT, 13.4)]]),
        [Ok(vec!["(1.2+2.5)---(2.5+1.2)".to_string()])]
    );
}

#[test]
fn quarter_kilo_plates_add_up() {
    let mut gym = home_gym();
    gym.plates = plates(&[(1.25, 8), (2.5, 2)]);
    assert_eq!(
        plate_notes(
            &gym,
            &[
                vec![barbell(STRAIGHT, 13.5), dumbbell(4.5)],
                vec![pair(9.0)]
            ]
        ),
        [
            Ok(vec![
                "(1.25+2.5)---(2.5+1.25)".to_string(),
                "(1.25)---(1.25)".to_string()
            ]),
            Ok(vec!["(1.25)---(1.25) (1.25)---(1.25)".to_string()]),
        ]
    );
}

#[test]
fn unreachable_weights_are_found_quickly_in_large_inventories() {
    let mut gym = home_gym();
    gym.plates = plates(&[(1.25, 20), (2.5, 20), (5.0, 20), (10.0, 20), (25.0, 20)]);

    let start = Instant::now();
    let result = plate_notes(
        &gym,
        &[vec![dumbbell(100.1)], vec![barbell(STRAIGHT, 300.1)]],
    );
    let elapsed = start.elapsed();

    assert!(
        result
            .iter()
            .all(|r| *r == Err(PlateError::UnreachableWeight)),
        "{result:?}"
    );
    assert!(elapsed < Duration::from_secs(5), "took {elapsed:?}");
}

#[test]
fn weights_that_cannot_be_loaded_are_unreachable() {
    // Lighter than the bar, than the bar and the vest, uneven on a barbell, off the plates there
    // are, over all of them and not divisible between two dumbbells
    for loading in [
        barbell(STRAIGHT, 5.0),
        with_vest(25.0),
        barbell(STRAIGHT, 69.0),
        dumbbell(15.5),
        barbell(STRAIGHT, 200.0),
        pair(32.1),
    ] {
        assert_eq!(
            error(vec![loading.clone()]),
            PlateError::UnreachableWeight,
            "{loading:?}"
        );
    }
}

#[test]
fn different_loads_on_the_only_bar_need_more_bars() {
    assert_eq!(
        error(vec![barbell(STRAIGHT, 70.0), barbell(STRAIGHT, 78.0)]),
        PlateError::NotEnoughBars
    );
    assert_eq!(
        error(vec![pair(44.0), pair(32.0)]),
        PlateError::NotEnoughBars
    );
}

#[test]
fn loads_that_only_fit_apart_need_more_plates() {
    let superset = vec![barbell(STRAIGHT, 90.0), pair(60.0)];
    for loading in &superset {
        assert!(plate_notes(&home_gym(), &[vec![loading.clone()]])[0].is_ok());
    }
    assert_eq!(error(superset), PlateError::NotEnoughPlates);
}

#[test]
fn a_superset_that_cannot_be_loaded_does_not_affect_the_others() {
    let before = vec![barbell(STRAIGHT, 70.0), dumbbell(31.0)];
    let after = vec![pair(44.0), with_vest(88.0)];
    let broken = vec![barbell(STRAIGHT, 69.0)];

    let result = plate_notes(&home_gym(), &[before.clone(), broken, after.clone()]);
    let alone = plate_notes(&home_gym(), &[before, after]);

    assert_eq!(result[1], Err(PlateError::UnreachableWeight));
    assert_eq!([&result[0], &result[2]], [&alone[0], &alone[1]]);
}

#[test]
fn large_inventories_are_solved_quickly_and_always_alike() {
    let mut gym = home_gym();
    gym.bars[DUMBBELL].count = 6;
    gym.plates = plates(&[
        (0.5, 20),
        (1.0, 20),
        (1.25, 20),
        (2.0, 20),
        (2.5, 20),
        (5.0, 20),
        (10.0, 20),
        (15.0, 20),
        (20.0, 20),
        (25.0, 20),
    ]);
    let supersets = vec![
        vec![
            barbell(STRAIGHT, 143.0),
            barbell(EZ, 57.0),
            pair(77.0),
            pair(67.0)
        ];
        6
    ];

    let start = Instant::now();
    let result = plate_notes(&gym, &supersets);
    let elapsed = start.elapsed();

    assert!(result.iter().all(Result::is_ok), "{result:?}");
    assert_eq!(result, plate_notes(&gym, &supersets));
    // Generous, as the tests run unoptimized and in parallel
    assert!(elapsed < Duration::from_secs(5), "took {elapsed:?}");
}

/// Mounts of the two dumbbells in the notes of a pair.
fn pair_mounts(notes: &str) -> (String, String) {
    let (a, b) = notes.split_once(' ').expect("two mounts");
    (a.to_string(), b.to_string())
}

#[test]
fn a_pair_of_dumbbells_is_loaded_alike_even_with_more_plates() {
    // The barbell takes two plates of 2 kg, so there are no longer enough of them for two
    // (2+2)---(2+2) dumbbells, which the fewest plates alone would split
    let notes = notes(&[vec![barbell(STRAIGHT, 60.0), pair(20.0)]]);

    let (first, second) = pair_mounts(&notes[0][1]);
    assert_eq!(first, second);
}

#[test]
fn a_pair_of_dumbbells_is_loaded_alike_on_its_own() {
    for weight in (8..=80).step_by(2) {
        let notes = notes(&[vec![pair(weight as f32)]]);
        let (first, second) = pair_mounts(&notes[0][0]);
        assert_eq!(first, second, "{weight} kg");
    }
}

#[test]
fn a_pair_of_dumbbells_that_cant_be_loaded_alike_is_loaded_as_it_fits() {
    // A single plate of 6 kg, so only one dumbbell can hold it
    let inventory = Inventory {
        bars: vec![Bar {
            kind: BarKind::Dumbbell,
            weight: hundredths(2.0),
            weights: Vec::new(),
            count: 2,
        }],
        plates: plates(&[(6.0, 1), (3.0, 4), (2.0, 3)]),
    };
    let pair = Loading {
        bar: 0,
        ..pair(28.0)
    };

    let notes = plate_notes(&inventory, &[vec![pair]]).remove(0).unwrap();

    let (first, second) = pair_mounts(&notes[0]);
    assert_ne!(first, second);
}

/// The home gym with a pair of adjustable dumbbells, the fourth of its bars.
fn with_adjustable() -> Inventory {
    let mut gym = home_gym();
    gym.bars.push(Bar {
        kind: BarKind::AdjustableDumbbell,
        weight: 0,
        weights: [2.5, 5.0, 7.5, 10.0].map(hundredths).to_vec(),
        count: 2,
    });
    gym
}

/// `bars` adjustable dumbbells of `weight` in total.
fn adjustable(bars: u8, weight: f32) -> Loading {
    Loading {
        bars,
        ..barbell(3, weight)
    }
}

#[test]
fn adjustable_dumbbells_tell_the_weight_to_select() {
    let vest = Loading {
        ballast: with_vest(0.0).ballast,
        ..adjustable(2, 40.0)
    };
    let supersets = [
        vec![adjustable(1, 7.5)],
        vec![adjustable(2, 15.0)],
        vec![vest],
        // Each one with its own weight, along with a bar that keeps the plates
        vec![
            adjustable(1, 5.0),
            adjustable(1, 10.0),
            barbell(STRAIGHT, 46.0),
        ],
        // Shared by the exercises, set again for each one
        vec![
            adjustable(2, 10.0),
            adjustable(1, 10.0),
            adjustable(2, 15.0),
        ],
    ];
    let notes: Vec<Vec<String>> = plate_notes(&with_adjustable(), &supersets)
        .into_iter()
        .map(Result::unwrap)
        .collect();
    assert_eq!(notes[0], ["7.5"]);
    assert_eq!(notes[1], ["2×7.5"]);
    assert_eq!(notes[2], ["vest + 2×10"]);
    assert_eq!(notes[3], ["5", "10", "(20)---(20)"]);
    assert_eq!(notes[4], ["2×5", "10", "2×7.5"]);
    let plan = plate_plan(&with_adjustable(), &supersets);
    assert_eq!(plan[4].as_ref().unwrap().1.bars[3], 2);
}

#[test]
fn adjustable_dumbbells_are_limited_to_their_weights_and_units() {
    let supersets = [
        vec![adjustable(1, 6.0)],
        vec![adjustable(2, 30.0)],
        vec![adjustable(3, 15.0), adjustable(1, 10.0)],
    ];
    assert_eq!(
        plate_notes(&with_adjustable(), &supersets),
        [
            Err(PlateError::UnreachableWeight),
            Err(PlateError::UnreachableWeight),
            Err(PlateError::NotEnoughBars),
        ]
    );
}
