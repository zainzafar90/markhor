#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::symlink;

use support::checkpoint::{read, restore, rig, turn, write};
use uuid::Uuid;

#[tokio::test]
async fn restoring_never_overwrites_an_unselected_scratch_named_file() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;

    write(&rig.repo, "README.md.markhor-restore", "user bytes\n");

    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, "README.md.markhor-restore"), "user bytes\n");
}

#[tokio::test]
async fn restoring_never_follows_a_scratch_symlink_into_git() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;
    let config = read(&rig.repo, ".git/config");

    symlink(".git/config", rig.repo.join("README.md.markhor-restore")).unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, ".git/config"), config);
    assert!(rig.repo.join("README.md.markhor-restore").is_symlink());
}

#[tokio::test]
async fn restoring_never_writes_through_a_scratch_hard_link() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;
    let config = read(&rig.repo, ".git/config");

    std::fs::hard_link(
        rig.repo.join(".git/config"),
        rig.repo.join("README.md.markhor-restore"),
    )
    .unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, ".git/config"), config);
    assert_eq!(read(&rig.repo, "README.md.markhor-restore"), config);
}
