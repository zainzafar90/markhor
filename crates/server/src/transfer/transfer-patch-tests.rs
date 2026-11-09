#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::Command;

use super::{Patch, build_patch};

const POINTER: &str = "version https://git-lfs.github.com/spec/v1\n\
    oid sha256:4d7a214614ab2935c943f9e0ff69d22eadbb8f32b1258daaa5e2ca24d17e2393\nsize 12345\n";

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .unwrap();

    assert!(done.success(), "{args:?}");
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();

    git(dir.path(), &["init", "-q"]);
    std::fs::write(dir.path().join("a.txt"), "one\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-qm", "base"]);

    dir
}

async fn build(repo: &Path) -> (Patch, Vec<u8>) {
    let scratch = tempfile::tempdir().unwrap();
    let out = scratch.path().join("patch");
    let built = build_patch(repo, &scratch.path().join("work"), &out)
        .await
        .unwrap();

    (built, std::fs::read(&out).unwrap_or_default())
}

#[tokio::test]
async fn a_new_lfs_pointer_is_refused_with_its_own_outcome() {
    let repo = repo();

    std::fs::write(repo.path().join("big.bin"), POINTER).unwrap();

    assert_eq!(build(repo.path()).await.0, Patch::LfsPointers);
}

#[tokio::test]
async fn a_changed_lfs_pointer_is_refused_even_when_only_its_oid_moved() {
    let repo = repo();

    std::fs::write(repo.path().join("big.bin"), POINTER).unwrap();
    git(repo.path(), &["add", "."]);
    git(repo.path(), &["commit", "-qm", "pointer"]);
    std::fs::write(
        repo.path().join("big.bin"),
        POINTER.replace("size 12345", "size 999"),
    )
    .unwrap();

    assert_eq!(build(repo.path()).await.0, Patch::LfsPointers);
}

#[tokio::test]
async fn plain_changes_are_not_mistaken_for_pointers() {
    let repo = repo();

    std::fs::write(repo.path().join("a.txt"), "two\n").unwrap();

    assert!(matches!(
        build(repo.path()).await.0,
        Patch::Built { files: 1, .. }
    ));
}

fn git_out(dir: &Path, args: &[&str]) -> String {
    let done = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();

    String::from_utf8(done.stdout).unwrap()
}

#[tokio::test]
async fn staged_and_unstaged_edits_come_back_where_they_were() {
    let source = repo();
    let path = source.path();

    std::fs::write(path.join("a.txt"), "one\nstaged\n").unwrap();
    std::fs::write(path.join("kept.txt"), "new\n").unwrap();
    git(path, &["add", "a.txt", "kept.txt"]);
    std::fs::write(path.join("a.txt"), "one\nstaged\nloose\n").unwrap();
    std::fs::write(path.join("loose.txt"), "free\n").unwrap();

    let before = git_out(path, &["status", "--porcelain"]);
    let (built, bytes) = build(path).await;

    assert!(matches!(built, Patch::Built { files: 3, .. }));
    assert_eq!(git_out(path, &["status", "--porcelain"]), before);

    let target = repo();
    let scratch = target.path().join(".git").join("markhor-apply");

    let marker = target.path().join(".git").join("markhor-applying");

    crate::transfer::patch_apply::apply_sealed(target.path(), &scratch, bytes, &marker)
        .await
        .unwrap();

    assert_eq!(git_out(target.path(), &["status", "--porcelain"]), before);
    assert_eq!(
        git_out(target.path(), &["diff", "--cached"]),
        git_out(path, &["diff", "--cached"])
    );
    assert_eq!(
        std::fs::read_to_string(target.path().join("a.txt")).unwrap(),
        "one\nstaged\nloose\n"
    );
}

#[tokio::test]
async fn an_unstage_after_the_index_copy_still_carries_the_edit() {
    use crate::transfer::patch_diff::{Diffed, both_sections, copy_index};

    let repo = repo();
    let work = tempfile::tempdir().unwrap();
    let index = work.path().join("index");
    let list = work.path().join("list");
    let out = work.path().join("patch");

    std::fs::write(repo.path().join("a.txt"), "two\n").unwrap();
    git(repo.path(), &["add", "a.txt"]);
    copy_index(repo.path(), &index).await.unwrap();
    git(repo.path(), &["reset", "-q"]);

    let diffed = both_sections(repo.path(), &index, &list, &out)
        .await
        .unwrap();

    assert!(matches!(diffed, Diffed::Bytes(bytes) if bytes > 0));
}

#[tokio::test]
async fn a_patch_with_nothing_staged_has_no_section_mark() {
    let repo = repo();

    std::fs::write(repo.path().join("a.txt"), "two\n").unwrap();

    let (_, bytes) = build(repo.path()).await;

    assert!(
        !String::from_utf8(bytes)
            .unwrap()
            .contains(super::super::patch_sections::UNSTAGED_MARK)
    );
}
