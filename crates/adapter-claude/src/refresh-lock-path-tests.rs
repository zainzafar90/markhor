use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;

use super::RefreshLock;

#[test]
fn secure_storage_directory_precedes_config_and_empty_uses_home() {
    if let Some(root) = std::env::var_os("ZENRO_REFRESH_PATH_TEST") {
        let root = PathBuf::from(root);
        let lock = RefreshLock::in_config(Some(&root.join("config")));

        assert!(lock.held(), "credential directory refresh was missed");

        return;
    }

    let root = tempfile::tempdir().unwrap();

    for dir in ["config", "secure", "home/.claude"] {
        std::fs::create_dir_all(root.path().join(dir)).unwrap();
    }

    for storage in [root.path().join("secure").into_os_string(), "".into()] {
        let held_root = if storage.is_empty() {
            root.path().join("home/.claude")
        } else {
            PathBuf::from(&storage)
        };

        std::fs::create_dir(held_root.join(".oauth_refresh.lock")).unwrap();

        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "refresh_lock::path_tests::secure_storage_directory_precedes_config_and_empty_uses_home", "--nocapture"])
            .env("ZENRO_REFRESH_PATH_TEST", root.path())
            .env("HOME", root.path().join("home"))
            .env("CLAUDE_SECURESTORAGE_CONFIG_DIR", storage)
            .status()
            .unwrap();

        std::fs::remove_dir(held_root.join(".oauth_refresh.lock")).unwrap();

        assert!(status.success(), "secure storage precedence was ignored");
    }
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
