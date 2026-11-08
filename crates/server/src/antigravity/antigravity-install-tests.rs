use super::*;
use crate::antigravity::layout::{installed_version, marker_path};
use crate::antigravity::test_kit::{
    ENTRY, HARNESS, Reply, archive, live, names, pin_for, serve, zip_of,
};

#[tokio::test]
async fn a_verified_archive_unpacks_and_only_then_becomes_executable() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, &bytes, "1.0.0");
    let (_keep, cancel) = live();
    let entry = install(root.path(), &pin, &Limits::default(), cancel)
        .await
        .unwrap();

    assert_eq!(std::fs::read_to_string(&entry).unwrap(), "one");
    assert_eq!(
        entry.metadata().unwrap().permissions().mode() & 0o111,
        0o111
    );
    assert_eq!(
        installed_version(root.path(), ENTRY).as_deref(),
        Some("1.0.0")
    );
    assert_eq!(names(root.path()), ["current"]);
}

#[tokio::test]
async fn reinstalling_replaces_the_old_install_whole() {
    let root = tempfile::tempdir().unwrap();
    let first = archive("one");
    let second = zip_of(&[(ENTRY, b"two"), (HARNESS, b"h"), ("lib/new", b"n")]);

    for (bytes, version) in [(&first, "1.0.0"), (&second, "1.1.0")] {
        let pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, bytes, version);
        let (_keep, cancel) = live();

        install(root.path(), &pin, &Limits::default(), cancel)
            .await
            .unwrap();
    }

    let live_dir = current_dir(root.path());

    assert_eq!(
        std::fs::read_to_string(live_dir.join(ENTRY)).unwrap(),
        "two"
    );
    assert!(live_dir.join("lib/new").is_file());
    assert!(!live_dir.join("lib/helper").exists());
    assert!(marker_path(&live_dir).is_file());
    assert_eq!(names(root.path()), ["current"]);
}

#[tokio::test]
async fn a_failed_reinstall_keeps_the_working_install() {
    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, &bytes, "1.0.0");
    let (_keep, cancel) = live();

    install(root.path(), &pin, &Limits::default(), cancel)
        .await
        .unwrap();

    let mut bad = pin.clone();

    bad.sha256 = "1".repeat(64);

    let (_keep, cancel) = live();

    assert!(
        install(root.path(), &bad, &Limits::default(), cancel)
            .await
            .is_err()
    );
    assert_eq!(
        installed_version(root.path(), ENTRY).as_deref(),
        Some("1.0.0")
    );
    assert_eq!(names(root.path()), ["current"]);
}
