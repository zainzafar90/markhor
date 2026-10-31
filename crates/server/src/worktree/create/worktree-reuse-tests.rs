use std::time::Duration;

use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::WorktreeState;
use rusqlite::params;

use crate::worktree::move_test_world::{git, world};
use crate::worktree::reuse::admit_reuse;
use crate::worktree::row::{change_state, find_worktree};

pub(super) async fn abandon(world: &crate::worktree::move_test_world::World) {
    let (id, chat, meta) = (world.id, world.chat, world.ctx.store.meta());

    world
        .ctx
        .store
        .write(move |tx| {
            tx.execute(
                "UPDATE conversations SET archived_at = 'now' WHERE conversation_id = ?1",
                [chat.to_string()],
            )?;
            let old = find_worktree(tx, id)?.unwrap();

            change_state(tx, meta, &old, WorktreeState::Abandoned).map(|_| ())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reuse_rechecks_removal_after_waiting_for_the_folder_lock() {
    let world = world().await;

    abandon(&world).await;

    let held = world
        .ctx
        .folders
        .acquire_or_busy(world.folder.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let project = world
        .ctx
        .store
        .read(move |conn| Ok(find_worktree(conn, world.id)?.unwrap().project_id))
        .await
        .unwrap();
    let mut reuse = Box::pin(admit_reuse(&world.ctx, Some(world.id), project));

    assert!(
        tokio::time::timeout(Duration::from_millis(40), &mut reuse)
            .await
            .is_err()
    );

    let (id, meta) = (world.id, world.ctx.store.meta());

    world
        .ctx
        .store
        .write(move |tx| {
            let old = find_worktree(tx, id)?.unwrap();

            change_state(tx, meta, &old, WorktreeState::Removed).map(|_| ())
        })
        .await
        .unwrap();
    drop(held);

    assert_eq!(reuse.await.err().unwrap().code(), ErrorCode::NotFound);
}

#[tokio::test]
async fn reuse_rejects_dirty_merged_and_script_running_folders() {
    let world = world().await;

    abandon(&world).await;

    let project = world
        .ctx
        .store
        .read(move |conn| Ok(find_worktree(conn, world.id)?.unwrap().project_id))
        .await
        .unwrap();
    let allowed = admit_reuse(&world.ctx, Some(world.id), project)
        .await
        .unwrap();

    drop(allowed);
    std::fs::write(world.folder.join("feature"), "feature").unwrap();

    assert_eq!(
        admit_reuse(&world.ctx, Some(world.id), project)
            .await
            .err()
            .unwrap()
            .code(),
        ErrorCode::GitBusy
    );
    git(&world.folder, &["add", "feature"]);
    git(&world.folder, &["commit", "-qm", "feature"]);

    let chat = world.chat;

    world.ctx.store.write(move |tx| {
        tx.execute("INSERT INTO script_runs (run_id, conversation_id, name, command, trigger, status, started_at) VALUES ('run', ?1, 'dev', 'sleep', 'manual', 'running', 'now')", params![chat.to_string()])?;

        Ok(())
    }).await.unwrap();

    assert_eq!(
        admit_reuse(&world.ctx, Some(world.id), project)
            .await
            .err()
            .unwrap()
            .code(),
        ErrorCode::GitBusy
    );

    world
        .ctx
        .store
        .write(|tx| {
            tx.execute("DELETE FROM script_runs", [])?;
            Ok(())
        })
        .await
        .unwrap();
    git(
        &world.project,
        &["merge", "-q", "--ff-only", "markhor/test"],
    );

    assert_eq!(
        admit_reuse(&world.ctx, Some(world.id), project)
            .await
            .err()
            .unwrap()
            .code(),
        ErrorCode::GitBusy
    );
}

#[tokio::test]
async fn stale_archive_state_cannot_resurrect_a_replaced_worktree() {
    let world = world().await;
    let (id, meta) = (world.id, world.ctx.store.meta());

    world
        .ctx
        .store
        .write(move |tx| {
            let old = find_worktree(tx, id)?.unwrap();

            change_state(tx, meta, &old, WorktreeState::Removed)?;
            assert!(!change_state(tx, meta, &old, WorktreeState::Abandoned)?);
            assert!(!change_state(tx, meta, &old, WorktreeState::Merged)?);
            assert_eq!(
                find_worktree(tx, id)?.unwrap().state,
                WorktreeState::Removed
            );

            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reuse_refuses_unknown_merge_state() {
    let world = world().await;

    abandon(&world).await;
    std::fs::write(world.folder.join("feature"), "feature").unwrap();
    git(&world.folder, &["add", "feature"]);
    git(&world.folder, &["commit", "-qm", "feature"]);
    git(&world.project, &["checkout", "--detach"]);
    git(&world.project, &["branch", "-D", "main"]);

    let project = world
        .ctx
        .store
        .read(move |conn| Ok(find_worktree(conn, world.id)?.unwrap().project_id))
        .await
        .unwrap();

    assert!(
        admit_reuse(&world.ctx, Some(world.id), project)
            .await
            .is_err()
    );
}
