#![allow(clippy::unwrap_used)]

use super::tests::{apply, git, marker, new_file, repo};

#[tokio::test]
async fn a_crash_between_the_apply_and_the_applied_row_never_applies_twice() {
    let repo = repo();
    let append = "diff --git a/log b/log\n--- a/log\n+++ b/log\n@@ -1 +1,2 @@\n x\n+x\n";

    std::fs::write(repo.path().join("log"), "x\n").unwrap();
    git(repo.path(), &["add", "log"]);
    git(repo.path(), &["commit", "-qm", "c"]);

    apply(repo.path(), append).await.unwrap();

    assert!(marker(repo.path()).exists());
    assert_eq!(
        std::fs::read_to_string(repo.path().join("log")).unwrap(),
        "x\nx\n"
    );

    /* restart: row says Staged, marker says ran */
    let again = apply(repo.path(), append).await.unwrap_err();

    assert!(again.to_string().contains("interrupted"), "{again}");
    assert_eq!(
        std::fs::read_to_string(repo.path().join("log")).unwrap(),
        "x\nx\n"
    );
}

#[tokio::test]
async fn a_patch_the_tool_refuses_leaves_no_marker_so_a_retry_can_run() {
    let repo = repo();
    let missing = "diff --git a/nope b/nope\n--- a/nope\n+++ b/nope\n@@ -1 +1 @@\n-a\n+b\n";

    assert!(apply(repo.path(), missing).await.is_err());
    assert!(!marker(repo.path()).exists());
    assert!(apply(repo.path(), &new_file("fine")).await.is_ok());
}
