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
