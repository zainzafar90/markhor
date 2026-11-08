use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::git::action_run::{git_step, step};
use crate::git::command::Tool;

async fn repo_with_hook(script: &str) -> tempfile::TempDir {
    let repo = tempfile::tempdir().unwrap();

    for args in [
        &["init", "-q"][..],
        &["config", "user.name", "t"],
        &["config", "user.email", "t@t"],
    ] {
        git_step(repo.path(), args).await.unwrap();
    }

    let hook = repo.path().join(".git/hooks/pre-commit");

    std::fs::write(&hook, script).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();

    repo
}

async fn commit_code(dir: &Path) -> ErrorCode {
    let error = step(Tool::Git, dir, &["commit", "-q", "-m", "x"])
        .await
        .unwrap_err();

    error.code()
}

#[tokio::test]
async fn a_hook_that_exits_nonzero_is_a_hook_failure() {
    let repo = repo_with_hook("#!/bin/sh\nexit 3\n").await;

    std::fs::write(repo.path().join("a"), "a").unwrap();
    git_step(repo.path(), &["add", "a"]).await.unwrap();

    assert_eq!(commit_code(repo.path()).await, ErrorCode::HookFailed);
}

#[tokio::test]
async fn an_installed_hook_that_passed_does_not_make_another_refusal_a_hook_failure() {
    let repo = repo_with_hook("#!/bin/sh\nexit 0\n").await;

    assert_eq!(commit_code(repo.path()).await, ErrorCode::GitFailed);
}
