use crate::utils::heart_rate::{SetHeartRate, sets_heart_rate};

/// One sample every 10 s from 0, the heart rate rising 10 bpm each time from 100.
fn samples(count: u32) -> (Vec<Option<u8>>, Vec<u32>) {
    (0..count)
        .map(|i| (Some(100 + 10 * i as u8), i * 10))
        .unzip()
}

fn hr(avg: u8, max: u8, min: u8, first: u8, last: u8) -> SetHeartRate {
    SetHeartRate {
        avg,
        max,
        min,
        first,
        last,
    }
}

#[test]
fn takes_the_samples_while_the_set_lasts() {
    let (hrs, times) = samples(6);

    let sets = sets_heart_rate(
        &hrs,
        &times,
        &[(0, Some(0), Some(25)), (1, Some(30), Some(30))],
    );

    assert_eq!(sets[&0], hr(110, 120, 100, 100, 120));
    assert_eq!(sets[&1], hr(140, 150, 130, 130, 150));
}

#[test]
fn ends_the_set_at_the_start_of_the_next_one() {
    let (hrs, times) = samples(6);

    // An edited duration longer than the time until the next set, given out of order
    let sets = sets_heart_rate(
        &hrs,
        &times,
        &[(1, Some(20), None), (0, Some(0), Some(300))],
    );

    assert_eq!(sets[&0], hr(105, 110, 100, 100, 110));
    // Without duration, up to the end
    assert_eq!(sets[&1], hr(135, 150, 120, 120, 150));
}

#[test]
fn skips_the_invalid_samples() {
    let hrs = vec![None, Some(120), None, Some(130), None];
    let times = vec![0, 10, 20, 30, 40];

    let sets = sets_heart_rate(
        &hrs,
        &times,
        &[(0, Some(0), Some(50)), (1, Some(40), Some(10))],
    );

    assert_eq!(sets[&0], hr(125, 130, 120, 120, 130));
    assert!(!sets.contains_key(&1));
}

#[test]
fn leaves_out_the_sets_without_start() {
    let (hrs, times) = samples(3);

    let sets = sets_heart_rate(
        &hrs,
        &times,
        &[(0, None, Some(10)), (1, Some(10), Some(10))],
    );

    assert_eq!(sets.keys().collect::<Vec<_>>(), [&1]);
}

#[test]
fn nothing_without_a_time_for_each_sample() {
    let (hrs, mut times) = samples(3);
    times.pop();

    assert!(sets_heart_rate(&hrs, &times, &[(0, Some(0), Some(30))]).is_empty());
    assert!(sets_heart_rate(&hrs, &[], &[(0, Some(0), Some(30))]).is_empty());
}
