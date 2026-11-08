#![allow(clippy::unwrap_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use super::require_signable;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();

    assert!(status.success());
}

fn signing_repo(exit: i32) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("fake-gpg");

    std::fs::write(&script, format!("#!/bin/sh\nexit {exit}\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["config", "commit.gpgsign", "true"]);
    git(
        dir.path(),
        &["config", "gpg.program", script.to_str().unwrap()],
    );

    dir
}

#[tokio::test]
async fn a_signer_that_cannot_run_unprompted_is_refused_up_front() {
    let dir = signing_repo(2);
    let error = require_signable(dir.path()).await.unwrap_err();

    assert!(error.to_string().contains("signing"));
}

#[tokio::test]
async fn a_working_signer_or_no_signing_passes() {
    let working = signing_repo(0);

    require_signable(working.path()).await.unwrap();
    git(working.path(), &["config", "commit.gpgsign", "false"]);
    require_signable(working.path()).await.unwrap();
}
