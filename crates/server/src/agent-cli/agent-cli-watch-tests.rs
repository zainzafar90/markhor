use std::path::Path;
use std::time::{Duration, Instant};

use tokio::io::AsyncWriteExt;

use super::{quoted, watched};
use crate::process::stop::group_alive;

async fn gone(group: u32, within: Duration) -> bool {
    let deadline = Instant::now() + within;

    while group_alive(group as i32).unwrap() {
        if Instant::now() >= deadline {
            return false;
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    true
}

#[tokio::test]
async fn a_watched_command_and_its_children_end_when_the_parent_side_closes() {
    let mut child = watched(Path::new("/bin/sh"), &["-c", "sleep 60 & wait"])
        .spawn()
        .unwrap();
    let group = child.id().unwrap();
    let mut stdin = child.stdin.take().unwrap();

    stdin.write_all(b"go\n").await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    drop(stdin);

    assert!(
        tokio::time::timeout(Duration::from_secs(10), child.wait())
            .await
            .is_ok(),
        "the updater outlived its parent"
    );
    assert!(
        gone(group, Duration::from_secs(8)).await,
        "a child stayed alive"
    );
}

#[tokio::test]
async fn a_parent_that_dies_before_it_releases_the_command_runs_nothing() {
    let marker = tempfile::tempdir().unwrap().keep().join("ran");
    let script = format!("touch '{}'", marker.display());
    let mut child = watched(Path::new("/bin/sh"), &["-c", &script])
        .spawn()
        .unwrap();

    drop(child.stdin.take());
    tokio::time::timeout(Duration::from_secs(5), child.wait())
        .await
        .unwrap()
        .unwrap();

    assert!(!marker.exists(), "the command ran before it was owned");
}

#[tokio::test]
async fn a_term_before_the_parent_side_closes_cannot_free_a_resistant_child() {
    let mut child = watched(
        Path::new("/bin/sh"),
        &["-c", "(trap '' TERM; sleep 60) & wait"],
    )
    .spawn()
    .unwrap();
    let group = child.id().unwrap();
    let mut stdin = child.stdin.take().unwrap();

    stdin.write_all(b"go\n").await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    /* what the boot sweep sends first */
    unsafe { libc::killpg(group as i32, libc::SIGTERM) };
    tokio::time::sleep(Duration::from_millis(300)).await;
    drop(stdin);
    let _ = tokio::time::timeout(Duration::from_secs(10), child.wait()).await;

    assert!(
        gone(group, Duration::from_secs(10)).await,
        "a TERM-resistant child outlived the watchdog"
    );
}

#[test]
fn a_quote_in_a_path_cannot_end_the_word() {
    assert_eq!(quoted("it's"), "'it'\\''s'");
}
