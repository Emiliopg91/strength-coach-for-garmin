use crate::{dao::activity_data::ActivityData, tests::common};

#[test]
fn first_coordinates_blob_roundtrip() {
    for point in [
        (0.0, 0.0),
        (59.9139, 10.7522),
        (-34.6037, -58.3816),
        (90.0, -180.0),
    ] {
        let mut data = common::additional_data(1);
        data.first_coordinates = Some(ActivityData::build_first_coordinates_blob(point));

        assert_eq!(data.first_coordinates.as_ref().map(Vec::len), Some(16));
        assert_eq!(data.get_first_coordinates(), Some(point));
    }
}

#[test]
fn first_coordinates_malformed_blob_is_none() {
    let blob = ActivityData::build_first_coordinates_blob((1.0, 2.0));

    for malformed in [
        Vec::new(),
        blob[..8].to_vec(),
        blob[..15].to_vec(),
        [&blob[..], &[0]].concat(),
    ] {
        let mut data = common::additional_data(1);
        data.first_coordinates = Some(malformed);

        assert!(data.get_first_coordinates().is_none());
    }
}

#[test]
fn semicircles_to_degrees_and_back() {
    const QUARTER_TURN: i32 = 1 << 30;

    assert_eq!(
        ActivityData::semicircles_to_degrees((0, 0)),
        Some((0.0, 0.0))
    );
    assert_eq!(
        ActivityData::semicircles_to_degrees((QUARTER_TURN, -QUARTER_TURN)),
        Some((90.0, -90.0))
    );
    assert_eq!(
        ActivityData::degrees_to_semicircles((90.0, -90.0)),
        (QUARTER_TURN, -QUARTER_TURN)
    );
    for point in [(123_456, -654_321), (i32::MIN + 1, i32::MAX - 1)] {
        let degrees = ActivityData::semicircles_to_degrees(point).unwrap();
        assert_eq!(ActivityData::degrees_to_semicircles(degrees), point);
    }
}

#[test]
fn semicircles_with_an_invalid_position_are_none() {
    let invalid = ActivityData::INVALID_POSITION;
    for point in [(invalid, 5), (5, invalid), (invalid, invalid)] {
        assert!(ActivityData::semicircles_to_degrees(point).is_none());
    }
}

#[test]
fn degrees_on_the_antimeridian_stay_a_valid_position() {
    let (lat, lon) = ActivityData::degrees_to_semicircles((0.0, 180.0));

    assert_eq!(lat, 0);
    assert_eq!(lon, ActivityData::INVALID_POSITION - 1);
    assert!(ActivityData::semicircles_to_degrees((lat, lon)).is_some());
}

#[test]
fn heart_rates_invalid_is_none() {
    let mut data = common::additional_data(1);
    data.heart_rates = Some(vec![60, 0, ActivityData::INVALID_HEAR_RATE, 254]);

    assert_eq!(
        data.get_heart_rates().unwrap(),
        vec![Some(60), Some(0), None, Some(254)]
    );
}

#[test]
fn missing_blobs_are_none() {
    let data = common::additional_data(1);
    assert!(data.get_first_coordinates().is_none());
    assert!(data.get_heart_rates().is_none());
}
