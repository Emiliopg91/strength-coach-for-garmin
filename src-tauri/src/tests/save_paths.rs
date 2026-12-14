use std::path::PathBuf;

use crate::{
    logic::{ensure_extension, safe_file_name},
    utils::constants::is_windows_device,
};

#[test]
fn save_path_gets_its_extension_only_when_missing() {
    assert_eq!(
        ensure_extension(PathBuf::from("/tmp/activity"), "fit"),
        PathBuf::from("/tmp/activity.fit")
    );
    assert_eq!(
        ensure_extension(PathBuf::from("/tmp/activity.FIT"), "fit"),
        PathBuf::from("/tmp/activity.FIT")
    );
    assert_eq!(
        ensure_extension(PathBuf::from("/tmp/v1.2"), "fit"),
        PathBuf::from("/tmp/v1.2.fit")
    );
}

#[test]
fn names_given_by_the_user_are_valid_file_names() {
    assert_eq!(safe_file_name(" Push/Pull "), "Push-Pull");
    assert_eq!(
        safe_file_name("Leg: 5x5?"),
        if cfg!(windows) {
            "Leg- 5x5-"
        } else {
            "Leg: 5x5?"
        }
    );
}

#[test]
fn windows_devices_are_told_apart_from_files() {
    for name in ["nul", "CON", "com1", "LPT9.txt", "aux.", "prn .txt"] {
        assert!(is_windows_device(name), "{name}");
    }
    for name in ["null", "com", "com0", "com10", "console", "my.nul"] {
        assert!(!is_windows_device(name), "{name}");
    }
}
