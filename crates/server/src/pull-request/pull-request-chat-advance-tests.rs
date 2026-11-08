use std::path::Path;
use std::process::Command;

use super::{Advance, advance, move_head};
use crate::git::repo::commit_of;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t.invalid"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();

    assert!(out.status.success(), "{args:?}: {out:?}");

    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn commit(dir: &Path, text: &str) -> String {
    std::fs::write(dir.join("a.txt"), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", text]);

    git(dir, &["rev-parse", "HEAD"])
}

fn repo() -> (tempfile::TempDir, String, String) {
    let dir = tempfile::tempdir().unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);

    let first = commit(dir.path(), "one");
    let second = commit(dir.path(), "two");

    git(dir.path(), &["reset", "-q", "--hard", &first]);

    (dir, first, second)
}

#[tokio::test]
async fn a_staged_change_in_the_diff_stops_the_move() {
    let (dir, first, second) = repo();

    std::fs::write(dir.path().join("a.txt"), "mine").unwrap();
    git(dir.path(), &["add", "a.txt"]);

    let moved = move_head(dir.path(), &first, &second).await.unwrap();

    assert!(!moved);
    assert_eq!(git(dir.path(), &["rev-parse", "HEAD"]), first);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("a.txt")).unwrap(),
        "mine"
    );
    assert_eq!(
        git(dir.path(), &["diff", "--cached", "--name-only"]),
        "a.txt"
    );
}

#[tokio::test]
async fn a_head_that_moved_under_us_stops_the_move() {
    let (dir, first, second) = repo();
    let other = commit(dir.path(), "three");

    assert!(!move_head(dir.path(), &first, &second).await.unwrap());
    assert_eq!(git(dir.path(), &["rev-parse", "HEAD"]), other);
}

#[tokio::test]
async fn a_clean_checkout_moves_and_a_dirty_one_names_why() {
    let (dir, first, second) = repo();

    assert!(move_head(dir.path(), &first, &second).await.unwrap());
    assert_eq!(commit_of(dir.path(), "HEAD").await.unwrap(), second);

    git(dir.path(), &["reset", "-q", "--hard", &first]);
    std::fs::write(dir.path().join("b.txt"), "x").unwrap();
    git(dir.path(), &["add", "b.txt"]);

    let left = advance(dir.path(), &second, None).await.unwrap();

    assert!(matches!(left, Advance::Left(reason) if reason.contains("uncommitted")));
}

fn marker_gone(dir: &Path) -> bool {
    let out = Command::new("git")
        .args(["rev-parse", "--verify", "-q", super::MOVING_REF])
        .current_dir(dir)
        .output()
        .unwrap();

    !out.status.success()
}

#[tokio::test]
async fn a_move_cut_short_after_read_tree_is_undone_on_the_next_open() {
    let (dir, first, second) = repo();

    git(dir.path(), &["update-ref", super::MOVING_REF, &second]);
    git(dir.path(), &["read-tree", "-m", "-u", &first, &second]);

    let moved = advance(dir.path(), &second, None).await.unwrap();

    assert_eq!(moved, Advance::Moved);
    assert_eq!(commit_of(dir.path(), "HEAD").await.unwrap(), second);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("a.txt")).unwrap(),
        "two"
    );
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
    assert!(marker_gone(dir.path()));
}

#[tokio::test]
async fn a_failed_head_swap_restores_the_old_tree() {
    let (dir, first, second) = repo();

    std::fs::write(dir.path().join(".git/HEAD.lock"), "").unwrap();

    assert!(!move_head(dir.path(), &first, &second).await.unwrap());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("a.txt")).unwrap(),
        "one"
    );
    assert_eq!(git(dir.path(), &["diff", "--cached", "--name-only"]), "");
    assert!(marker_gone(dir.path()));
}
