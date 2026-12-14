use std::thread;

use tauri_plugin_log::log::error;

use crate::{dto::notifications::NotificationDefinition, utils::isolation::is_isolated};

/// Fires a native desktop notification, on a background thread.
pub fn show_notification(notification: NotificationDefinition) {
    if is_isolated() {
        return;
    }

    thread::spawn(move || {
        if let Err(e) = send(&notification) {
            error!("Error while showing notification: {e}");
        }
    });
}

/// Through `notify-send`.
#[cfg(target_os = "linux")]
fn send(notification: &NotificationDefinition) -> Result<(), String> {
    use crate::{
        constants::{APP_TITLE, ICON_PATH},
        utils::appimage::system_command,
    };

    let icon_param = format!("--icon={}", *ICON_PATH);
    let expire_param = format!("--expire-time={}", notification.kind.get_timeout());
    let app_name_param = format!("--app-name={}", APP_TITLE);

    let args = [
        notification.title.as_str(),
        notification.body.as_str(),
        icon_param.as_str(),
        expire_param.as_str(),
        app_name_param.as_str(),
    ];

    let status = system_command("notify-send")
        .args(args)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("exit code {:?}", status.code()))
    }
}

/// As a toast. Windows only offers two durations, and keeps every toast in its notification center.
#[cfg(windows)]
fn send(notification: &NotificationDefinition) -> Result<(), String> {
    use tauri_winrt_notification::{Duration, Toast};

    use crate::{constants::WINDOWS_APP_ID, dto::notifications::NotificationKind};

    // What a short toast stays on screen; a long one, 25s
    const SHORT_DURATION: std::time::Duration = std::time::Duration::from_secs(7);

    // Only an app with a shortcut in the start menu can send toasts, which the installer creates
    let app_id = if cfg!(debug_assertions) {
        Toast::POWERSHELL_APP_ID
    } else {
        WINDOWS_APP_ID
    };
    let duration = match notification.kind {
        NotificationKind::Persistant => Duration::Long,
        NotificationKind::Custom(time) if time > SHORT_DURATION => Duration::Long,
        NotificationKind::Temporal | NotificationKind::Custom(_) => Duration::Short,
    };
    Toast::new(app_id)
        .title(&notification.title)
        .text1(&notification.body)
        .duration(duration)
        .show()
        .map_err(|e| e.to_string())
}
