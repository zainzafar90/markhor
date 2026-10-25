use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::{RefreshLock, refresh_root};

#[test]
fn secure_storage_directory_precedes_config_and_empty_uses_home() {
    let home = Some("/home".into());
    let config = Path::new("/config");

    assert_eq!(
        refresh_root(Some("/secure".into()), home.clone(), Some(config)),
        Some(PathBuf::from("/secure"))
    );
    assert_eq!(
        refresh_root(Some("".into()), home.clone(), Some(config)),
        Some(PathBuf::from("/home/.claude"))
    );
    assert_eq!(
        refresh_root(None, home, Some(config)),
        Some(config.to_path_buf())
    );
}

#[test]
fn legacy_lock_uses_the_real_config_directory() {
    let root = tempfile::tempdir().unwrap();
    let real = root.path().join("real");
    let config = root.path().join("alias");

    std::fs::create_dir(&real).unwrap();
    symlink(&real, &config).unwrap();
    std::fs::create_dir(root.path().join("real.lock")).unwrap();

    assert!(RefreshLock::in_config(Some(&config)).held());
}

#[test]
fn unreadable_lock_is_not_treated_as_absent() {
    let root = tempfile::tempdir().unwrap();
    let lock = root.path().join(".oauth_refresh.lock");

    symlink(&lock, &lock).unwrap();

    assert!(RefreshLock::in_config(Some(root.path())).held());
}
