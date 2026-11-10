#![allow(clippy::unwrap_used)]

use std::process::Command;

use super::fetch;

#[tokio::test]
async fn a_remote_named_like_an_option_is_not_one() {
    let dir = tempfile::tempdir().unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .unwrap();

    assert!(status.success());
    assert!(fetch(dir.path(), "--all").await.is_err());
}
