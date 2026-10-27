#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::Command;

use super::{check_patch, scan_patch};
use crate::transfer::target_worktree::apply_patch;

fn new_file(path: &str, mode: &str) -> String {
    format!(
        "diff --git a/{path} b/{path}\nnew file mode {mode}\nindex 0000000..e69de29\n\
         --- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+x\n"
    )
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let done = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .unwrap();

    assert!(done.success());

    dir
}

fn patch_file(dir: &Path, text: &str) -> std::path::PathBuf {
    let path = dir.join("incoming.patch");

    std::fs::write(&path, text).unwrap();

    path
}

#[test]
fn plain_files_pass_and_links_and_submodules_are_refused() {
    assert!(scan_patch(new_file("a.txt", "100644").as_bytes()).is_ok());
    assert!(scan_patch(new_file("run.sh", "100755").as_bytes()).is_ok());

    for mode in ["120000", "160000", "0120000", "120755", "12000x", ""] {
        assert!(
            scan_patch(new_file("x", mode).as_bytes()).is_err(),
            "mode {mode}"
        );
    }
}

#[test]
fn changing_an_existing_link_is_refused_by_the_index_line_or_the_mode_change() {
    let edit = "diff --git a/l b/l\nindex 1111111..2222222 120000\n--- a/l\n+++ b/l\n";
    let chmod = "diff --git a/f b/f\nold mode 100644\nnew mode 120000\n";

    assert!(scan_patch(edit.as_bytes()).is_err());
    assert!(scan_patch(chmod.as_bytes()).is_err());
    assert!(scan_patch(b"diff --git a/f b/f\nindex 1111111..2222222 100644\n").is_ok());
}

#[test]
fn binary_content_that_expands_past_the_cap_is_refused() {
    let bomb = "GIT binary patch\nliteral 999999999\nzcmV\n\nliteral 0\nHcmV\n";
    let sane = "GIT binary patch\nliteral 2048\nzcmV\n\nliteral 0\nHcmV\n";

    assert!(scan_patch(bomb.as_bytes()).is_err());
    assert!(scan_patch(sane.as_bytes()).is_ok());
}

#[test]
fn a_binary_delta_is_refused_because_its_result_size_is_hidden() {
    let delta = "GIT binary patch\ndelta 12\nzcmV\n\ndelta 9\nHcmV\n";

    assert!(scan_patch(delta.as_bytes()).is_err());
}

#[tokio::test]
async fn more_files_than_the_limit_are_refused_before_git_applies_any() {
    let repo = repo();
    let many: String = (0..5_001)
        .map(|n| new_file(&format!("f{n}"), "100644"))
        .collect();
    let patch = patch_file(repo.path(), &many);

    assert!(check_patch(repo.path(), &patch).await.is_err());
    assert!(!repo.path().join("f0").exists());

    let few = patch_file(repo.path(), &new_file("only", "100644"));

    assert!(check_patch(repo.path(), &few).await.is_ok());
}

#[tokio::test]
async fn paths_into_git_internals_or_outside_the_worktree_never_apply() {
    let repo = repo();

    for path in [".git/hooks/post-checkout", "sub/.git/config", "../escape"] {
        let patch = patch_file(repo.path(), &new_file(path, "100755"));

        assert!(apply_patch(repo.path(), &patch).await.is_err(), "{path}");
    }

    assert!(!repo.path().join(".git/hooks/post-checkout").exists());
    assert!(!repo.path().join("sub").exists());
    assert!(!repo.path().parent().unwrap().join("escape").exists());
}
