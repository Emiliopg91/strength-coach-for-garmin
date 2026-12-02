use std::path::Path;

use crate::utils::appimage::without_appdir;

#[test]
fn without_appdir_keeps_only_the_paths_of_the_system() {
    let appdir = Path::new("/tmp/.mount_abc");

    assert_eq!(
        without_appdir(
            "/tmp/.mount_abc/usr/bin/:/usr/local/bin:/tmp/.mount_abcd/bin:/usr/bin",
            appdir
        )
        .as_deref(),
        Some("/usr/local/bin:/tmp/.mount_abcd/bin:/usr/bin")
    );
    // Extended by the launcher from an unset variable
    assert_eq!(
        without_appdir("/tmp/.mount_abc/usr/lib/:/tmp/.mount_abc/lib/:", appdir),
        None
    );
    assert_eq!(without_appdir("/tmp/.mount_abc", appdir), None);
}
