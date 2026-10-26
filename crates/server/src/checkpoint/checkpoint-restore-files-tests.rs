#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io;

use super::*;
use crate::files::write_facts::Kind;

#[test]
fn a_present_file_has_facts_and_a_missing_one_is_absent() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/a.rs"), "x").unwrap();

    let (_, facts) = existing(dir.path(), "src/a.rs").unwrap().unwrap();

    assert_eq!(facts.kind, Kind::File);
    assert!(existing(dir.path(), "src/none.rs").unwrap().is_none());
    assert!(existing(dir.path(), "missing/a.rs").unwrap().is_none());
}

#[test]
fn a_path_through_a_symlink_or_into_git_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();

    std::os::unix::fs::symlink(outside.path(), dir.path().join("link")).unwrap();

    for path in ["link/a.rs", ".git/config", ".GIT/config", "../a", "/etc/x"] {
        let refused = existing(dir.path(), path).err().unwrap();

        assert_eq!(refused.kind(), io::ErrorKind::InvalidInput, "{path}");
    }
}

#[test]
fn a_symlink_leaf_is_reported_not_followed() {
    let dir = tempfile::tempdir().unwrap();

    std::os::unix::fs::symlink("/etc/hosts", dir.path().join("hosts")).unwrap();

    let (_, facts) = existing(dir.path(), "hosts").unwrap().unwrap();

    assert_eq!(facts.kind, Kind::Symlink);
}
