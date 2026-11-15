#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::process::Command;

use crate::project_search::index_list::list_paths;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap();

    assert!(status.success());
}

#[tokio::test]
async fn files_marked_binary_by_attributes_are_not_listed_like_git_grep() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let root = dir.path();

    git(root, &["init", "-q"]);
    std::fs::write(
        root.join(".gitattributes"),
        "*.dat binary\nsub/*.raw -diff\n",
    )
    .unwrap();
    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(root.join("a.txt"), "needle\n").unwrap();
    std::fs::write(root.join("b.dat"), "needle\n").unwrap();
    std::fs::write(root.join("sub/c.raw"), "needle\n").unwrap();
    std::fs::write(root.join("sub/d.txt"), "needle\n").unwrap();

    let listed = list_paths(root).await.unwrap();

    assert_eq!(listed, [".gitattributes", "a.txt", "sub/d.txt"]);
}

#[tokio::test]
async fn a_repo_without_attributes_lists_everything_without_the_extra_pass() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let root = dir.path();

    git(root, &["init", "-q"]);
    std::fs::write(root.join("a.dat"), "x\n").unwrap();

    assert_eq!(list_paths(root).await.unwrap(), ["a.dat"]);
}

#[tokio::test]
async fn attributes_kept_outside_the_listed_files_still_apply() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let root = dir.path();

    git(root, &["init", "-q"]);
    std::fs::write(root.join(".git/info/attributes"), "*.dat binary\n").unwrap();
    std::fs::write(root.join("a.txt"), "needle\n").unwrap();
    std::fs::write(root.join("b.dat"), "needle\n").unwrap();

    assert_eq!(list_paths(root).await.unwrap(), ["a.txt"]);
}
