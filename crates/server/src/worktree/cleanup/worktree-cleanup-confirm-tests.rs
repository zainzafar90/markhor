#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::worktree_cleanup::{CleanupReport, CleanupRequest};
use markhor_contract::write::ArchiveConversation;

use crate::conversation::archive::archive_conversation;
use crate::worktree::cleanup_run::run_cleanup;
use crate::worktree::move_test_world::{World, git, world};

async fn archived_merged(world: &World) {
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
}

async fn preview(world: &World) -> CleanupReport {
    run_cleanup(
        &world.ctx,
        serde_json::from_value(serde_json::json!({ "dry_run": true })).unwrap(),
    )
    .await
    .unwrap()
}

async fn confirm(world: &World, ids: &[markhor_contract::ids::WorktreeId]) -> CleanupReport {
    let request: CleanupRequest = serde_json::from_value(serde_json::json!({
        "dry_run": false,
        "ids": ids,
    }))
    .unwrap();

    run_cleanup(&world.ctx, request).await.unwrap()
}

#[tokio::test]
async fn newly_eligible_worktree_is_not_in_the_confirmed_preview() {
    let world = world().await;
    let plan = preview(&world).await;

    assert!(plan.removed.is_empty());

    archived_merged(&world).await;

    let ids: Vec<_> = plan.removed.iter().map(|row| row.worktree_id).collect();
    let report = confirm(&world, &ids).await;

    assert!(report.removed.is_empty());
    assert!(world.folder.exists());
}

#[tokio::test]
async fn confirmed_worktree_is_kept_when_it_becomes_dirty() {
    let world = world().await;

    archived_merged(&world).await;

    let plan = preview(&world).await;

    assert_eq!(plan.removed.len(), 1);

    std::fs::write(world.folder.join("unconfirmed"), "keep\n").unwrap();

    let report = confirm(&world, &[world.id]).await;

    assert!(report.removed.is_empty());
    assert_eq!(report.kept.len(), 1);
    assert!(world.folder.exists());
}

#[tokio::test]
async fn confirmed_worktree_reports_busy_and_disabled_cleanup() {
    let world = world().await;

    archived_merged(&world).await;

    let guard = world
        .ctx
        .folders
        .acquire_or_busy(&world.folder.to_string_lossy(), std::time::Duration::ZERO)
        .await
        .unwrap();
    let report = confirm(&world, &[world.id]).await;

    assert!(report.removed.is_empty());
    assert_eq!(report.skipped.len(), 1);
    assert!(report.skipped[0].reason.contains("busy"));

    drop(guard);
    world
        .ctx
        .store
        .write(|tx| crate::worktree::config::store_after_merge(tx, false))
        .await
        .unwrap();

    let report = confirm(&world, &[world.id]).await;

    assert!(report.removed.is_empty());
    assert_eq!(report.skipped.len(), 1);
    assert!(world.folder.exists());
}

#[tokio::test]
async fn confirmed_eligible_worktree_is_removed() {
    let world = world().await;

    archived_merged(&world).await;

    let report = confirm(&world, &[world.id]).await;

    assert_eq!(report.removed.len(), 1);
    assert_eq!(report.removed[0].worktree_id, world.id);
    assert!(report.kept.is_empty());
    assert!(report.skipped.is_empty());
    assert!(!world.folder.exists());
}

#[tokio::test]
async fn confirmed_missing_and_out_of_scope_ids_are_reported() {
    let world = world().await;
    let missing = markhor_contract::ids::WorktreeId::new_v7();
    let project = markhor_contract::ids::ProjectId::new_v7();
    let report = run_cleanup(
        &world.ctx,
        serde_json::from_value(serde_json::json!({
            "dry_run": false,
            "ids": [missing, world.id],
            "project_id": project,
        }))
        .unwrap(),
    )
    .await
    .unwrap();

    assert!(report.removed.is_empty());
    assert_eq!(report.skipped.len(), 2);
    assert_eq!(report.skipped[0].worktree_id, missing);
    assert_eq!(report.skipped[1].worktree_id, world.id);
    assert!(world.folder.exists());
}

#[tokio::test]
async fn one_unreadable_worktree_does_not_abort_the_pass() {
    let world = world().await;

    std::fs::remove_dir_all(&world.folder).unwrap();

    let report = preview(&world).await;

    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].worktree_id, world.id);
}
