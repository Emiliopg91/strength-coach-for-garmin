pub mod errors;

use std::{
    io::Write,
    process::{Command, ExitStatus, Stdio},
};

use errors::{Result, UdevError};

use crate::utils::{appimage::system_command, constants};

/// Rules granting the user access to Garmin devices and keeping them out of the desktop's MTP stack.
const RULES: &str =
    include_str!("../../../resources/linux/udev/99-strength-coach-for-garmin.rules");

/// Writes the rules `$1` to the file `$2`, removes the rest of arguments and applies the rules.
const INSTALL_SCRIPT: &str = r#"set -e
printf '%s\n' "$1" > "$2"
shift 2
rm -f "$@"
udevadm control --reload-rules
udevadm trigger"#;

pub struct UdevManager {}

impl UdevManager {
    pub fn is_root() -> bool {
        unsafe { libc::geteuid() == 0 }
    }

    /// Whether the installed rules file holds the current rules: missing or outdated (as when it
    /// still has the rule starting the app on device connection, since removed) means reinstalling.
    pub fn rules_up_to_date() -> bool {
        std::fs::read_to_string(constants::RULE_FILE).is_ok_and(|s| s.trim() == RULES.trim())
    }

    /// Writes the rules file and reloads udev. Must run as root.
    pub fn write_rules_file() -> Result<()> {
        let mut command = system_command("sh");
        Self::add_install_args(&mut command);
        Self::check_status(command.status()?)
    }

    /// Writes the rules file and reloads udev through sudo, feeding `password` to its stdin. Fails
    /// with `UdevError::WrongPassword` if sudo rejects it.
    ///
    /// Root runs a shell script and not this executable, which it can't read inside an AppImage:
    /// the mount is only accessible to the user.
    pub fn write_rules_file_with_sudo(password: &str) -> Result<()> {
        let mut command = system_command("sudo");
        // Ignore cached credentials, read the password from stdin and print no prompt
        command.args(["-k", "-S", "-p", "", "sh"]);
        Self::add_install_args(&mut command);

        let mut child = command
            // sudo's messages are matched below, so they must not be localized
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::inherit())
            .stderr(Stdio::piped())
            .spawn()?;

        // Dropping stdin sends EOF, so a rejected password is not retried
        if let Some(mut stdin) = child.stdin.take() {
            writeln!(stdin, "{password}")?;
        }

        let output = child.wait_with_output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() && stderr.contains("incorrect password") {
            return Err(UdevError::WrongPassword);
        }
        eprint!("{stderr}");

        Self::check_status(output.status)
    }

    /// Adds to `command`, a shell, the arguments to run the installation script.
    fn add_install_args(command: &mut Command) {
        command
            .args(["-c", INSTALL_SCRIPT, "sh", RULES, constants::RULE_FILE])
            .args(constants::LEGACY_RULE_FILES);
    }

    fn check_status(status: ExitStatus) -> Result<()> {
        if status.success() {
            Ok(())
        } else {
            Err(UdevError::Failed(status))
        }
    }
}
