#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::Value;
use uuid::Uuid;

use support::checkpoint::{digest, files, preview, reason, restore, rig, two_turns};
use support::workspace::{error_code, git};

#[tokio::test]
async fn restore_never_moves_head_the_index_or_a_branch() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let head = git(&rig.repo, &["rev-parse", "HEAD"]);
    let git_dir = digest(&rig.repo.join(".git"));

    restore(&rig, first, Uuid::now_v7(), &["README.md", "new.txt"]).await;

    assert_eq!(git(&rig.repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&rig.repo, &["branch", "--list"]), "* main");
    assert_eq!(
        digest(&rig.repo.join(".git")),
        git_dir,
        "index and refs untouched"
    );
}

#[tokio::test]
async fn a_folder_that_is_gone_refuses_the_restore() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;

    std::fs::remove_dir_all(&rig.repo).unwrap();

    let reply = restore(&rig, first, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 404, "{}", reply.body);
    assert_eq!(error_code(&reply), "path_not_found");
}

#[tokio::test]
async fn a_file_whose_saved_content_was_pruned_is_listed_and_blocks_the_restore() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let blob = git(&rig.repo, &["rev-parse", "HEAD:README.md"]);
    let (first, _) = two_turns(&rig).await;
    let object = rig
        .repo
        .join(".git/objects")
        .join(&blob[..2])
        .join(&blob[2..]);

    std::fs::remove_file(object).unwrap();

    let dry = preview(&rig, first).await;

    assert_eq!(
        files(&dry)[0],
        ("README.md".into(), "write".into(), "unavailable".into())
    );
    assert_eq!(reason(&dry, "README.md").as_deref(), Some("content_pruned"));

    let reply = restore(&rig, first, Uuid::now_v7(), &["README.md", "new.txt"]).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(error_code(&reply), "checkpoint_unavailable");
    assert!(
        rig.repo.join("new.txt").exists(),
        "no partial restore is written"
    );
}

#[tokio::test]
async fn a_path_outside_the_dry_run_list_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let reply = restore(&rig, first, Uuid::now_v7(), &["../outside.txt"]).await;
    let value: Value = reply.value();

    assert_eq!(reply.status, 400, "{value}");
}
