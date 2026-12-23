//! Removal of the entry that started the app with the system, an option of the versions up to 7.2.0:
//! without the option, the user could no longer turn it off from the app.

/// Name of the entry.
#[cfg(target_os = "linux")]
const ENTRY: &str = "Strength Coach for Garmin";

/// Deletes the autostart entry previous versions left, if any.
#[cfg(target_os = "linux")]
pub fn remove_entry() {
    remove_entry_from(&super::constants::HOME_DIR.join(".config").join("autostart"));
}

/// Deletes the entry of the app in the autostart folder `dir`, only if the app wrote it: one the user
/// added from their desktop has the same name.
#[cfg(target_os = "linux")]
pub(crate) fn remove_entry_from(dir: &std::path::Path) {
    use tauri_plugin_log::log::{info, warn};

    let file = dir.join(format!("{ENTRY}.desktop"));
    let comment = format!("Comment={ENTRY} startup script");
    let written_by_app =
        std::fs::read_to_string(&file).is_ok_and(|entry| entry.lines().any(|line| line == comment));
    if !written_by_app {
        return;
    }
    match std::fs::remove_file(&file) {
        Ok(()) => info!("Deleted the autostart entry of previous versions"),
        Err(e) => warn!("Could not delete the autostart entry: {e}"),
    }
}

/// Deletes the autostart entry previous versions left, if any.
#[cfg(windows)]
pub fn remove_entry() {
    use tauri_plugin_log::log::{info, warn};
    use windows::{
        Win32::{
            Foundation::{ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
            System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RegDeleteKeyValueW},
        },
        core::w,
    };

    // For the whole system if the app was run as administrator when enabling it
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let res = unsafe {
            RegDeleteKeyValueW(
                root,
                w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"),
                w!("Strength Coach for Garmin"),
            )
        };
        match res {
            ERROR_SUCCESS => info!("Deleted the autostart entry of previous versions"),
            // Windows tells the lack of permission before whether there is an entry
            ERROR_FILE_NOT_FOUND | ERROR_ACCESS_DENIED => {}
            e => warn!("Could not delete the autostart entry: error {}", e.0),
        }
    }
}
