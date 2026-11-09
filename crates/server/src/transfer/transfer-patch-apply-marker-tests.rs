#![allow(clippy::unwrap_used)]

use super::tests::{apply, git, marker, new_file, repo};
use crate::op_error::OpError;

fn stale_edit() -> &'static str {
    "diff --git a/log b/log\n--- a/log\n+++ b/log\n@@ -1 +1 @@\n-y\n+z\n"
}

fn commit_log(repo: &std::path::Path) {
    std::fs::write(repo.join("log"), "x\n").unwrap();
    git(repo, &["add", "log"]);
    git(repo, &["commit", "-qm", "c"]);
}

#[tokio::test]
async fn a_staged_section_git_refuses_clears_the_marker_for_a_retry() {
    let repo = repo();

    commit_log(repo.path());

    let sealed = format!("{}\nmarkhor-unstaged\n", stale_edit());

    assert!(apply(repo.path(), &sealed).await.is_err());
    assert!(!marker(repo.path()).exists());
    assert!(apply(repo.path(), &new_file("fine")).await.is_ok());
}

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

#[tokio::test]
async fn a_conflicting_unstaged_section_rolls_the_staged_one_back() {
    let repo = repo();
    let missing = "diff --git a/nope b/nope\n--- a/nope\n+++ b/nope\n@@ -1 +1 @@\n-a\n+b\n";
    let sealed = format!("{}\nmarkhor-unstaged\n{missing}", new_file("staged.txt"));

    assert!(apply(repo.path(), &sealed).await.is_err());
    assert!(!repo.path().join("staged.txt").exists());
    assert!(!marker(repo.path()).exists());

    let index = std::process::Command::new("git")
        .args(["diff", "--cached", "--name-only"])
        .current_dir(repo.path())
        .output()
        .unwrap();

    assert!(index.stdout.is_empty());
    assert!(apply(repo.path(), &new_file("fine")).await.is_ok());
}

#[tokio::test]
async fn an_unknown_outcome_keeps_the_marker_through_undo() {
    let repo = repo();
    let scratch = repo.path().join(".git").join("markhor-apply");
    let marker = marker(repo.path());
    let cause = OpError::Persistence("git apply timed out".to_owned());

    std::fs::write(&marker, "").unwrap();

    let err = super::undo::undo(repo.path(), &scratch, &[], &marker, cause).await;

    assert!(matches!(err, Err(OpError::Persistence(_))));
    assert!(marker.exists());
}

fn done(success: bool, code: Option<i32>) -> super::Done {
    super::Done {
        success,
        code,
        stdout: Vec::new(),
        stderr: "killed".to_owned(),
    }
}

#[test]
fn only_a_normal_refusal_exit_counts_as_rejected() {
    let refusal = super::outcome(&done(false, Some(1)), "no");
    let signalled = super::outcome(&done(false, None), "no");
    let fatal = super::outcome(&done(false, Some(128)), "no");

    assert!(matches!(refusal, Err(OpError::Rejected { .. })));
    assert!(matches!(signalled, Err(OpError::Persistence(_))));
    assert!(matches!(fatal, Err(OpError::Persistence(_))));
    assert!(super::outcome(&done(true, Some(0)), "no").is_ok());
}
