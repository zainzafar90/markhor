#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::worktree::{Worktree, WorktreeState};
use markhor_contract::worktree_cleanup::CleanupReason;
use rusqlite::params;

use super::cleanup::reason_for;
use crate::worktree::config::Rules;
use crate::worktree::move_test_world::{World, git, world};
use crate::worktree::row::{find_worktree, store_state};

async fn settled_unmerged(world: &World) -> Worktree {
    std::fs::write(world.folder.join("work.txt"), "work\n").unwrap();
    git(&world.folder, &["add", "-A"]);
    git(&world.folder, &["commit", "-qm", "work"]);

    let id = world.id;

    world
        .ctx
        .store
        .write(move |tx| store_state(tx, id, WorktreeState::Abandoned))
        .await
        .unwrap();

    world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap()
}

async fn hold(world: &World, enabled: bool, moved_on_seq: Option<i64>) {
    let chat = world.chat.to_string();

    world
        .ctx
        .store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO schedule_tasks (task_id, name, prompt, schedule, time_zone, target,
                     target_conversation_id, enabled, created_by, anchor_at, next_due_at,
                     catch_up_minutes, limit_guard_percent, moved_on_seq, created_at)
                 VALUES ('t1', 'Resume', 'go', '{}', 'UTC', '{}', ?1, ?2, 'person', 1, 1, 60, 90,
                     ?3, '2026-11-08')",
                params![chat, enabled, moved_on_seq],
            )?;

            Ok(())
        })
        .await
        .unwrap();
}

const IDLE_NOW: Rules = Rules {
    after_merge: true,
    idle_days: Some(0),
};

#[tokio::test]
async fn a_settled_idle_worktree_qualifies_for_cleanup() {
    let world = world().await;
    let record = settled_unmerged(&world).await;
    let reason = reason_for(&world.ctx, &record, &IDLE_NOW).await.unwrap();

    assert_eq!(reason, Some(CleanupReason::Idle));
}

#[tokio::test]
async fn a_worktree_held_for_limit_recovery_is_never_idle() {
    let world = world().await;
    let record = settled_unmerged(&world).await;

    hold(&world, true, Some(7)).await;

    let reason = reason_for(&world.ctx, &record, &IDLE_NOW).await.unwrap();

    assert_eq!(reason, None);
}

#[tokio::test]
async fn a_finished_resume_task_does_not_hold_the_worktree() {
    let world = world().await;
    let record = settled_unmerged(&world).await;

    hold(&world, false, Some(7)).await;

    let reason = reason_for(&world.ctx, &record, &IDLE_NOW).await.unwrap();

    assert_eq!(reason, Some(CleanupReason::Idle));
}
