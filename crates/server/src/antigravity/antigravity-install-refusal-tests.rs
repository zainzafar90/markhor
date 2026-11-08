use std::time::Duration;

use crate::antigravity::error::{InstallError, Limits};
use crate::antigravity::install::install;
use crate::antigravity::test_kit::{ENTRY, Reply, archive, live, names, pin_for, serve, zip_of};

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
async fn an_archive_with_the_entry_but_no_harness_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let bytes = zip_of(&[(ENTRY, &b"x"[..])]);
    let pin = pin_for(&serve(Reply::Whole(bytes.clone())).await, &bytes, "1.0.0");
    let (_keep, cancel) = live();

    assert_eq!(
        install(root.path(), &pin, &Limits::default(), cancel).await,
        Err(InstallError::Archive)
    );
    assert!(names(root.path()).is_empty());
}
