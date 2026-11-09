use std::path::Path;
use std::process::Command;

use super::{Candidate, pick_remote, resolve_remote};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();

    assert!(status.success(), "{args:?}");
}

fn candidate(name: &str, key: &str, has_branch: bool) -> Candidate {
    Candidate {
        name: name.to_owned(),
        key: Some(key.to_owned()),
        has_branch,
    }
}

#[test]
fn remotes_naming_one_repo_resolve_to_the_first() {
    let picked = pick_remote(&[
        candidate("origin", "github.com/z/r", false),
        candidate("ssh", "github.com/z/r", false),
    ]);

    assert_eq!(picked, Ok("origin".to_owned()));
}

#[test]
fn the_one_remote_holding_the_branch_wins() {
    let picked = pick_remote(&[
        candidate("fork", "github.com/me/r", false),
        candidate("upstream", "github.com/z/r", true),
    ]);

    assert_eq!(picked, Ok("upstream".to_owned()));
}

#[test]
fn different_repos_with_the_branch_on_both_ask_once() {
    let picked = pick_remote(&[
        candidate("fork", "github.com/me/r", true),
        candidate("upstream", "github.com/z/r", true),
    ]);
    let message = picked.unwrap_err();

    assert!(message.contains("fork, upstream"), "{message}");
}

#[tokio::test]
async fn a_repo_with_two_urls_of_one_repo_and_no_upstream_resolves() {
    let dir = tempfile::tempdir().unwrap();

    git(dir.path(), &["init", "-q"]);
    git(
        dir.path(),
        &["remote", "add", "https", "https://github.com/z/r.git"],
    );
    git(
        dir.path(),
        &["remote", "add", "ssh", "git@github.com:z/r.git"],
    );

    let picked = resolve_remote(dir.path(), "feat").await.unwrap();

    assert_eq!(picked, Ok("https".to_owned()));
}
