use crate::garmin::connect::auth::credentials::parts::{
    MAX_PART_SIZE, MAX_VALUE_SIZE, count, join, split,
};

#[test]
fn values_are_split_in_parts_that_fit_and_joined_back() {
    for (len, expected) in [
        (0, 1),
        (1, 1),
        (MAX_PART_SIZE - 1, 1),
        (MAX_PART_SIZE, 2),
        (2 * MAX_PART_SIZE - 1, 2),
        (2 * MAX_PART_SIZE, 3),
        (MAX_VALUE_SIZE, 255),
    ] {
        let value: Vec<u8> = (0..len).map(|i| i as u8).collect();
        let parts = split(&value).unwrap();

        assert_eq!(parts.len(), expected, "{len} bytes");
        assert_eq!(count(&parts[0]), expected, "{len} bytes");
        assert!(parts.iter().all(|part| part.len() <= MAX_PART_SIZE));
        assert_eq!(join(&parts), value);
    }
}

#[test]
fn values_that_do_not_fit_are_not_split() {
    assert_eq!(split(&vec![0; MAX_VALUE_SIZE + 1]), None);
}
