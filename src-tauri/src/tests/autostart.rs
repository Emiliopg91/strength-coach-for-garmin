use std::fs;

use crate::utils::autostart::remove_entry_from;

#[test]
fn only_the_autostart_entry_of_the_app_is_deleted() {
    let dir = std::env::temp_dir().join(format!("st4g-autostart-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let entry = dir.join("Strength Coach for Garmin.desktop");
    let other = dir.join("Other.desktop");
    let written = "[Desktop Entry]\nName=Strength Coach for Garmin\n\
                   Comment=Strength Coach for Garmin startup script\nExec=/usr/bin/app ";
    fs::write(&other, written).unwrap();

    // Without an entry there is nothing to do
    remove_entry_from(&dir);

    fs::write(&entry, "[Desktop Entry]\nName=Strength Coach for Garmin\n").unwrap();
    remove_entry_from(&dir);
    assert!(entry.exists(), "one the user added was deleted");

    fs::write(&entry, written).unwrap();
    remove_entry_from(&dir);
    assert!(!entry.exists());
    assert!(other.exists());

    fs::remove_dir_all(&dir).unwrap();
}
