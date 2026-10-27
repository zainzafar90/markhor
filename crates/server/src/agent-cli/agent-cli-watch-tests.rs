use std::path::Path;
use std::time::Duration;

use super::{quoted, watched};

#[tokio::test]
async fn a_watched_command_and_its_children_end_when_the_parent_side_closes() {
    let mut command = watched(Path::new("/bin/sh"), &["-c", "sleep 60 & wait"]);
    let mut child = command.spawn().unwrap();
    let group = child.id().unwrap();

    tokio::time::sleep(Duration::from_millis(300)).await;
    drop(child.stdin.take());

    let ended = tokio::time::timeout(Duration::from_secs(10), child.wait()).await;

    assert!(ended.is_ok(), "the updater outlived its parent");

    let deadline = std::time::Instant::now() + Duration::from_secs(8);

    while crate::process::stop::group_alive(group as i32).unwrap() {
        assert!(std::time::Instant::now() < deadline, "a child stayed alive");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[test]
fn a_quote_in_a_path_cannot_end_the_word() {
    assert_eq!(quoted("it's"), "'it'\\''s'");
}
