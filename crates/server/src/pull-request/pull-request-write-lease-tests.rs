#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::Command;

use super::{delete_leased, lease_remote};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();

    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn remote_head(bare: &Path) -> String {
    git(
        bare,
        &["for-each-ref", "--format=%(objectname)", "refs/heads/fix"],
    )
}

#[tokio::test]
async fn a_push_after_the_check_keeps_the_branch() {
    let (bare, work) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (bare, work) = (bare.path(), work.path());

    git(bare, &["init", "-q", "--bare"]);
    git(work, &["init", "-q", "-b", "fix"]);
    git(work, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(work, &["remote", "add", "origin", bare.to_str().unwrap()]);
    git(work, &["push", "-q", "origin", "fix"]);

    let checked = git(work, &["rev-parse", "HEAD"]);

    git(work, &["commit", "-q", "--allow-empty", "-m", "two"]);
    git(work, &["push", "-q", "origin", "fix"]);

    let pushed = git(work, &["rev-parse", "HEAD"]);
    let error = delete_leased(work, "origin", "fix", &checked)
        .await
        .unwrap_err();

    assert!(format!("{error:?}").contains("new commits"), "{error:?}");
    assert_eq!(remote_head(bare), pushed);

    delete_leased(work, "origin", "fix", &pushed).await.unwrap();

    assert_eq!(remote_head(bare), "");
}

#[tokio::test]
async fn only_a_remote_that_pushes_to_this_repo_takes_the_lease() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();

    git(dir, &["init", "-q"]);
    git(
        dir,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/zain/site.git",
        ],
    );

    assert_eq!(
        lease_remote(dir, "Zain/Site").await.unwrap().as_deref(),
        Some("origin")
    );
    assert_eq!(lease_remote(dir, "zain/other").await.unwrap(), None);

    git(
        dir,
        &[
            "remote",
            "set-url",
            "--push",
            "origin",
            "https://github.com/zain/other.git",
        ],
    );

    assert_eq!(lease_remote(dir, "zain/site").await.unwrap(), None);
}
