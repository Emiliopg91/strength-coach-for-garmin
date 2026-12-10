use std::thread;

use tauri_plugin_log::log::error;

use crate::{
    constants::{APP_TITLE, ICON_PATH},
    dto::notifications::NotificationDefinition,
    utils::{appimage::system_command, isolation::is_isolated},
};

/// Fires a native desktop notification via `notify-send`, on a background thread.
pub fn show_notification(notification: NotificationDefinition) {
    if is_isolated() {
        return;
    }

    thread::spawn(move || {
        let icon_param = format!("--icon={}", *ICON_PATH);
        let expire_param = format!("--expire-time={}", notification.kind.get_timeout());
        let app_name_param = format!("--app-name={}", APP_TITLE);

        let args = vec![
            notification.title.as_str(),
            notification.body.as_str(),
            icon_param.as_str(),
            expire_param.as_str(),
            app_name_param.as_str(),
        ];

        match system_command("notify-send").args(args).status() {
            Ok(status) => {
                if !status.success() {
                    error!(
                        "Error while showing notification, exit code: {:?}",
                        status.code()
                    );
                }
            }
            Err(e) => {
                error!("Error while showing notification: {}", e);
            }
        }
    });
}
