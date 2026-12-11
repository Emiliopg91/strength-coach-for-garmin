use std::{
    env,
    ffi::OsStr,
    path::{Path, PathBuf},
    process::Command,
    sync::LazyLock,
};

use crate::utils::constants;

/// Variables the AppImage launcher sets to values that don't point into the image, so they can't be
/// told apart from those of the user.
const LAUNCHER_VARS: [&str; 5] = [
    "APPIMAGE",
    "ARGV0",
    "GTK_THEME",
    "OWD",
    "PYTHONDONTWRITEBYTECODE",
];

/// Folder where the AppImage this process runs from is mounted, `None` for any other package. The
/// executable must be in it, as the variable is also inherited from a parent that is an AppImage.
pub static APPDIR: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    let appdir = PathBuf::from(env::var_os("APPDIR")?).canonicalize().ok()?;
    env::current_exe()
        .ok()?
        .starts_with(&appdir)
        .then_some(appdir)
});

/// Command for a program of the system. From an AppImage, it runs without the environment that
/// makes programs load the libraries and modules of the image, which may not suit those of the
/// system. It never gets the profile variable a restart sets: an instance of the app it might start
/// must open the latest profile, as any other launch.
pub fn system_command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.env_remove(constants::PROFILE_ENV_VAR);
    if let Some(appdir) = APPDIR.as_deref() {
        for (name, value) in env::vars_os() {
            let Some(value) = value.to_str() else {
                continue;
            };
            if !value.contains(&*appdir.to_string_lossy()) {
                continue;
            }
            match without_appdir(value, appdir) {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        for name in LAUNCHER_VARS {
            command.env_remove(name);
        }
    }
    command
}

/// `value`, a path or a colon-separated list of them, without those in `appdir`. `None` if none is
/// left. Empty entries are dropped too: the launcher leaves them when extending an unset variable,
/// and they stand for the working directory.
pub(crate) fn without_appdir(value: &str, appdir: &Path) -> Option<String> {
    let paths: Vec<&str> = value
        .split(':')
        .filter(|path| !path.is_empty() && !Path::new(path).starts_with(appdir))
        .collect();
    (!paths.is_empty()).then(|| paths.join(":"))
}
