#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::worktree_cleanup::CleanupRequest;
use markhor_contract::write::ArchiveConversation;

use crate::conversation::archive::archive_conversation;
use crate::worktree::cleanup_run::run_cleanup;
use crate::worktree::list::list_worktrees;
use crate::worktree::move_test_world::{git, world};
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn listing_never_removes_a_merged_archived_worktree() {
    let world = world().await;

    std::fs::write(world.folder.join("feature"), "done\n").unwrap();
    git(&world.folder, &["add", "-A"]);
    git(&world.folder, &["commit", "-qm", "feature"]);
    git(&world.project, &["merge", "--ff-only", "markhor/test"]);
    archive_conversation(
        &world.ctx,
        world.chat,
        ArchiveConversation {
            remove_worktree: false,
        },
    )
    .await
    .unwrap();

    let id = world.id;
    let row = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let listed = list_worktrees(&world.ctx, Some(row.project_id))
        .await
        .unwrap();

    assert!(world.folder.exists(), "list must never delete a folder");
    assert_eq!(listed.worktrees.len(), 1);

    let cleaned = run_cleanup(
        &world.ctx,
        CleanupRequest {
            ids: None,
            project_id: Some(row.project_id),
            dry_run: false,
        },
    )
    .await
    .unwrap();

    assert_eq!(cleaned.removed.len(), 1);
    assert!(!world.folder.exists(), "explicit cleanup retains removal");
}

#[tokio::test]
async fn maintenance_runs_without_a_list_request() {
    let world = world().await;

    std::fs::write(world.folder.join("feature"), "done\n").unwrap();
    git(&world.folder, &["add", "-A"]);
    git(&world.folder, &["commit", "-qm", "feature"]);
    git(&world.project, &["merge", "--ff-only", "markhor/test"]);
    archive_conversation(
        &world.ctx,
        world.chat,
        ArchiveConversation {
            remove_worktree: false,
        },
    )
    .await
    .unwrap();

    let (stop, shutdown) = tokio::sync::watch::channel(false);
    let task = tokio::spawn(crate::worktree::maintenance::maintain_worktrees(
        world.ctx.clone(),
        shutdown,
    ));

    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        while world.folder.exists() {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();

    stop.send(true).unwrap();
    task.await.unwrap();

    assert!(!world.folder.exists());
}
