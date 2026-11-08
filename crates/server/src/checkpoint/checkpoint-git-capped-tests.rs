use std::time::Duration;

use crate::checkpoint::git::{Deadline, GitEnv};

fn deadline() -> Deadline {
    Deadline::after(Duration::from_secs(10))
}

#[tokio::test]
async fn output_within_the_cap_comes_back_whole() {
    let dir = tempfile::tempdir().unwrap();
    let out = GitEnv::bare(dir.path())
        .ok_capped(&["--version"], 1024, deadline())
        .await
        .unwrap();

    assert!(String::from_utf8(out).unwrap().starts_with("git version"));
}

#[tokio::test]
async fn output_over_the_cap_is_refused_not_cut() {
    let dir = tempfile::tempdir().unwrap();
    let error = GitEnv::bare(dir.path())
        .ok_capped(&["--version"], 5, deadline())
        .await
        .unwrap_err();

    assert!(error.to_string().contains("over 5 bytes"), "{error}");
}

#[tokio::test]
async fn a_failing_command_reports_gits_own_words() {
    let dir = tempfile::tempdir().unwrap();
    let error = GitEnv::bare(dir.path())
        .ok_capped(&["rev-parse", "--verify", "nope"], 1024, deadline())
        .await
        .unwrap_err();

    assert!(error.to_string().contains("rev-parse"), "{error}");
}
