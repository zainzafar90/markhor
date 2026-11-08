use std::path::Path;
use std::process::Command;

use crate::pull_request::repo::{remote_name, resolve_repo};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();

    assert!(status.success(), "{args:?}");
}

fn two_remotes() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();

    git(dir.path(), &["init", "-q"]);
    git(
        dir.path(),
        &["remote", "add", "alpha", "https://github.com/zain/one.git"],
    );
    git(
        dir.path(),
        &["remote", "add", "beta", "https://github.com/zain/two.git"],
    );

    dir
}

#[tokio::test]
async fn several_remotes_with_no_origin_stop_without_a_gh_mark() {
    let dir = two_remotes();

    assert!(resolve_repo(dir.path()).await.is_err());
}

#[tokio::test]
async fn a_base_mark_names_the_remote_and_its_repo() {
    let dir = two_remotes();

    git(dir.path(), &["config", "remote.beta.gh-resolved", "base"]);

    assert_eq!(remote_name(dir.path()).await.unwrap(), "beta");
    assert_eq!(resolve_repo(dir.path()).await.unwrap(), "zain/two");
}

#[tokio::test]
async fn a_named_mark_wins_over_origin() {
    let dir = two_remotes();

    git(
        dir.path(),
        &["remote", "add", "origin", "https://github.com/zain/one.git"],
    );
    git(
        dir.path(),
        &["config", "remote.alpha.gh-resolved", "zain/up"],
    );

    assert_eq!(remote_name(dir.path()).await.unwrap(), "alpha");
    assert_eq!(resolve_repo(dir.path()).await.unwrap(), "zain/up");
}
