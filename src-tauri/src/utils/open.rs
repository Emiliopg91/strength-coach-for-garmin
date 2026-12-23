//! Opening of files and web pages with the programs the user has for them.

use std::ffi::OsStr;

/// Opens `target`, a file or a URL, with the program the user has for it, without waiting for it.
#[cfg(target_os = "linux")]
pub(super) fn open(target: &OsStr) {
    use tauri_plugin_log::log::error;

    use crate::utils::appimage::system_command;

    let mut command = tokio::process::Command::from(system_command("xdg-open"));
    command.arg(target);
    tauri::async_runtime::spawn(async move {
        if let Err(e) = command.status().await {
            error!("Could not run xdg-open: {e}");
        }
    });
}

/// Opens `target`, a file or a URL, with the program the user has for it, without waiting for it.
#[cfg(windows)]
pub(super) fn open(target: &OsStr) {
    use tauri_plugin_log::log::error;
    use windows::{
        Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        core::{HSTRING, PCWSTR, w},
    };

    let wide = HSTRING::from(target);
    let res = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &wide,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // An error code under 32, else a meaningless handle
    if res.0 as usize <= 32 {
        error!(
            "Could not open {}: error {}",
            target.display(),
            res.0 as usize
        );
    }
}
