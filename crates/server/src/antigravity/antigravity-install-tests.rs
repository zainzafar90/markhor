use std::time::Duration;

use tokio::sync::watch;

use super::*;
use crate::antigravity::layout::{installed_version, marker_path};
use crate::antigravity::test_kit::{ENTRY, Reply, pin_for, serve, zip_of};

fn live() -> (watch::Sender<bool>, watch::Receiver<bool>) {
    watch::channel(false)
}

fn archive(entry_body: &str) -> Vec<u8> {
    zip_of(&[(ENTRY, entry_body.as_bytes()), ("lib/helper", b"help")])
}

fn names(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root)
        .unwrap()
        .map(|item| item.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    found.sort();

    found
}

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
async fn a_checksum_mismatch_installs_nothing_and_leaves_no_file_behind() {
    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let mut pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, &bytes, "1.0.0");

    pin.sha256 = "0".repeat(64);

    let (_keep, cancel) = live();
    let outcome = install(root.path(), &pin, &Limits::default(), cancel).await;

    assert_eq!(outcome, Err(InstallError::ChecksumMismatch));
    assert!(names(root.path()).is_empty());
}

#[tokio::test]
async fn a_truncated_download_fails_and_leaves_no_file_behind() {
    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let pin = pin_for(
        &serve(Reply::Truncated(bytes.clone())).await,
        &bytes,
        "1.0.0",
    );
    let (_keep, cancel) = live();
    let outcome = install(root.path(), &pin, &Limits::default(), cancel).await;

    assert!(matches!(
        outcome,
        Err(InstallError::Download | InstallError::ChecksumMismatch)
    ));
    assert!(names(root.path()).is_empty());
}

#[tokio::test]
async fn a_stalled_download_times_out_and_leaves_no_file_behind() {
    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let pin = pin_for(&serve(Reply::Stalls(bytes.clone())).await, &bytes, "1.0.0");
    let limits = Limits {
        stall: Duration::from_millis(300),
        ..Limits::default()
    };
    let (_keep, cancel) = live();

    assert_eq!(
        install(root.path(), &pin, &limits, cancel).await,
        Err(InstallError::TimedOut)
    );
    assert!(names(root.path()).is_empty());
}

#[tokio::test]
async fn a_cancelled_install_stops_at_once_and_leaves_no_file_behind() {
    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let pin = pin_for(&serve(Reply::Stalls(bytes.clone())).await, &bytes, "1.0.0");
    let (stop, cancel) = live();
    let limits = Limits::default();
    let run = install(root.path(), &pin, &limits, cancel);
    let (outcome, ()) = tokio::join!(run, async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        stop.send(true).unwrap();
    });

    assert_eq!(outcome, Err(InstallError::Cancelled));
    assert!(names(root.path()).is_empty());
}

#[tokio::test]
async fn an_oversized_archive_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, &bytes, "1.0.0");
    let limits = Limits {
        max_archive: 10,
        ..Limits::default()
    };
    let (_keep, cancel) = live();

    assert_eq!(
        install(root.path(), &pin, &limits, cancel).await,
        Err(InstallError::TooLarge)
    );
    assert!(names(root.path()).is_empty());
}

#[tokio::test]
async fn an_unpacked_size_over_the_limit_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let bytes = archive("one");
    let pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, &bytes, "1.0.0");
    let limits = Limits {
        max_unpacked: 4,
        ..Limits::default()
    };
    let (_keep, cancel) = live();

    assert_eq!(
        install(root.path(), &pin, &limits, cancel).await,
        Err(InstallError::Archive)
    );
    assert!(names(root.path()).is_empty());
}

#[tokio::test]
async fn an_archive_without_the_entry_or_with_an_escaping_path_is_refused() {
    for files in [
        vec![("other", &b"x"[..])],
        vec![("../escape", &b"x"[..]), (ENTRY, &b"x"[..])],
    ] {
        let root = tempfile::tempdir().unwrap();
        let bytes = zip_of(&files);
        let pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, &bytes, "1.0.0");
        let (_keep, cancel) = live();

        assert_eq!(
            install(root.path(), &pin, &Limits::default(), cancel).await,
            Err(InstallError::Archive)
        );
        assert!(names(root.path()).is_empty());
    }
}

#[tokio::test]
async fn reinstalling_replaces_the_old_install_whole() {
    let root = tempfile::tempdir().unwrap();
    let first = archive("one");
    let second = zip_of(&[(ENTRY, b"two"), ("lib/new", b"n")]);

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
