#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::Duration;

use markhor_adapter_fake::Point;
use markhor_contract::ids::CommandId;
use serde_json::json;

use support::checkpoint::{rig, two_turns};
use support::control::reached;
use support::flow::page;
use support::rewind::{rewind, shown};
use support::workspace::{git, worktree_chat, worktrees};

#[tokio::test]
async fn listing_worktrees_never_waits_for_cleanup_and_explicit_cleanup_retries() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let (chat, created) = worktree_chat(&rig.client, rig.project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());

    std::fs::write(folder.join("feature.txt"), "feature\n").unwrap();
    git(folder, &["add", "-A"]);
    git(folder, &["commit", "-qm", "feature"]);

    let branch = git(folder, &["branch", "--show-current"]);

    git(&rig.repo, &["merge", "-q", "--ff-only", &branch]);
    rig.client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    let target = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| block.command_id.is_some())
        .min_by_key(|block| block.ordinal)
        .unwrap()
        .block_id
        .0;
    let expected = shown(&rig.client, rig.chat).await;

    rig.barriers.arm(Point::MidRestore);

    let mut restoring = Box::pin(rewind(
        &rig.client,
        rig.chat,
        CommandId::new_v7(),
        &target,
        expected,
        Some(vec!["README.md", "new.txt"]),
    ));

    tokio::select! {
        reply = &mut restoring => panic!("rewind missed the restore barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::MidRestore) => {}
    }

    let listed =
        tokio::time::timeout(Duration::from_secs(5), worktrees(&rig.client, rig.project)).await;

    rig.barriers.release(Point::MidRestore);

    assert!(listed.is_ok(), "cleanup must not wait on a held folder");
    assert!(folder.is_dir(), "a held folder is never removed");
    assert_eq!(restoring.await.status, 200);
    rig.client
        .post("/v1/worktrees/cleanup", &json!({ "dry_run": false }))
        .await;
    assert!(
        !folder.exists(),
        "explicit cleanup removes the released folder"
    );
    rig.server.stop();
}
