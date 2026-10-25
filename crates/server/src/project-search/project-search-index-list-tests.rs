use std::process::Command;

use super::*;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();

    assert!(status.success());
}

#[test]
fn git_internals_worktrees_and_climbing_paths_are_never_listed() {
    for bad in [
        "",
        "/etc/passwd",
        ".git/config",
        "a/.git/hooks/x",
        "../x",
        "a/../x",
        "a//b",
        ".zenro-worktrees/w/a.txt",
    ] {
        assert!(!keep(bad), "{bad:?}");
    }

    for good in [
        "a.txt",
        "src/ui/a.tsx",
        ".github/ci.yml",
        ".zenro-worktrees-x",
    ] {
        assert!(keep(good), "{good:?}");
    }
}

#[tokio::test]
async fn a_repo_lists_tracked_and_untracked_in_one_sorted_order_like_git_grep() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    git(root, &["init", "-q"]);
    std::fs::write(root.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(root.join("b.txt"), "b\n").unwrap();
    git(root, &["add", "-A"]);
    std::fs::write(root.join("a.txt"), "a\n").unwrap();
    std::fs::write(root.join("x.log"), "x\n").unwrap();

    let listed = list_paths(root).await.unwrap();

    assert_eq!(listed, [".gitignore", "a.txt", "b.txt"]);
}

#[tokio::test]
async fn a_plain_folder_respects_gitignore_and_skips_binaries() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    std::fs::write(root.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(root.join("a.txt"), "a\n").unwrap();
    std::fs::write(root.join("x.log"), "x\n").unwrap();
    std::fs::write(root.join("bin.dat"), b"a\0b").unwrap();

    let mut listed = list_paths(root).await.unwrap();

    listed.sort();

    assert_eq!(listed, [".gitignore", "a.txt"]);
}

#[tokio::test]
async fn an_empty_plain_folder_lists_nothing_instead_of_failing() {
    let dir = tempfile::tempdir().unwrap();

    assert!(list_paths(dir.path()).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_missing_folder_is_an_error() {
    let dir = tempfile::tempdir().unwrap();

    assert!(list_paths(&dir.path().join("gone")).await.is_err());
}
