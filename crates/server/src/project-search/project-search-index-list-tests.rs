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
        ".markhor-worktrees/w/a.txt",
    ] {
        assert!(!keep(bad), "{bad:?}");
    }

    for good in [
        "a.txt",
        "src/ui/a.tsx",
        ".github/ci.yml",
        ".markhor-worktrees-x",
    ] {
        assert!(keep(good), "{good:?}");
    }
}

#[tokio::test]
async fn a_repo_lists_tracked_and_untracked_in_one_sorted_order_like_git_grep() {
    let dir = crate::files::real_tempdir::real_tempdir();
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
    let dir = crate::files::real_tempdir::real_tempdir();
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
    let dir = crate::files::real_tempdir::real_tempdir();

    assert!(list_paths(dir.path()).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_missing_folder_is_an_error() {
    let dir = crate::files::real_tempdir::real_tempdir();

    assert!(list_paths(&dir.path().join("gone")).await.is_err());
}

#[test]
fn only_grep_exits_zero_and_one_are_a_listing() {
    let exit = |code| Listed {
        success: code == Some(0),
        code,
        stdout: Vec::new(),
        stderr: "fatal".to_owned(),
    };

    assert!(grep_exit_ok(&exit(Some(0))).is_ok());
    assert!(grep_exit_ok(&exit(Some(1))).is_ok());
    assert!(grep_exit_ok(&exit(Some(128))).is_err());
    assert!(grep_exit_ok(&exit(None)).is_err());
}

fn listing(names: impl Iterator<Item = String>) -> Vec<u8> {
    names
        .map(|name| format!("{name}\0"))
        .collect::<String>()
        .into_bytes()
}

#[test]
fn a_scope_decides_the_path_limit_not_the_whole_listing() {
    let wide = listing(
        (0..MAX_PATHS + 5)
            .map(|index| format!("other/f{index}.txt"))
            .chain(["src/a.txt".to_owned(), "src/b/c.txt".to_owned()]),
    );

    assert!(matches!(raw_paths(&wide, None), Err(ListFailed::TooLarge)));

    let scoped = raw_paths(&wide, Some("src")).unwrap();

    assert_eq!(scoped, [b"src/a.txt".to_vec(), b"src/b/c.txt".to_vec()]);
}

#[tokio::test]
async fn a_scope_limits_the_listing_in_and_out_of_a_repo() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let root = dir.path();

    std::fs::create_dir(root.join("a")).unwrap();
    std::fs::create_dir(root.join("b")).unwrap();
    std::fs::write(root.join("a/x.txt"), "x\n").unwrap();
    std::fs::write(root.join("b/y.txt"), "y\n").unwrap();

    assert_eq!(list_scoped(root, Some("a")).await.unwrap(), ["a/x.txt"]);

    git(root, &["init", "-q"]);

    assert_eq!(list_scoped(root, Some("b")).await.unwrap(), ["b/y.txt"]);
}
