#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use markhor_contract::worktree::{Worktree, WorktreeStatus};

use super::{STATUS_FRESH_FOR, StatusCache};
use crate::worktree::move_test_world::{World, world};
use crate::worktree::row::find_worktree;

async fn measured(world: &World, record: &Worktree, expected: Option<u32>) -> WorktreeStatus {
    tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            let status = world
                .ctx
                .statuses
                .snapshot(vec![record.clone()], &world.ctx.sizes)
                .remove(0);
            let ready = world
                .ctx
                .statuses
                .entries
                .lock()
                .unwrap()
                .get(&record.worktree_id)
                .is_some_and(|entry| !entry.refreshing && entry.at.is_some());

            if ready && status.uncommitted == expected {
                return status;
            }

            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn cold_status_is_unknown_then_cached_counts_follow_real_dirty_and_clean_files() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let cold = world
        .ctx
        .statuses
        .snapshot(vec![record.clone()], &world.ctx.sizes);

    assert_eq!((cold[0].uncommitted, cold[0].unpushed), (None, None));
    assert_eq!(measured(&world, &record, Some(0)).await.unpushed, Some(0));

    std::fs::write(world.folder.join("scratch"), "work\n").unwrap();
    tokio::time::sleep(STATUS_FRESH_FOR).await;

    assert_eq!(
        measured(&world, &record, Some(1)).await.uncommitted,
        Some(1)
    );

    std::fs::remove_file(world.folder.join("scratch")).unwrap();
    tokio::time::sleep(STATUS_FRESH_FOR).await;

    assert_eq!(
        measured(&world, &record, Some(0)).await.uncommitted,
        Some(0)
    );
}

#[tokio::test]
async fn failed_git_refresh_never_becomes_successful_clean_counts() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    measured(&world, &record, Some(0)).await;
    std::fs::rename(
        world.project.join(".git"),
        world.project.join("git-unavailable"),
    )
    .unwrap();
    tokio::time::sleep(STATUS_FRESH_FOR).await;

    let failed = measured(&world, &record, None).await;

    assert_eq!((failed.uncommitted, failed.unpushed), (None, None));
}

#[tokio::test]
async fn status_refreshes_share_the_eight_job_budget() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let cache = StatusCache::default();
    let permits = cache.jobs.clone().acquire_many_owned(8).await.unwrap();

    cache.snapshot(vec![record.clone()], &world.ctx.sizes);
    tokio::task::yield_now().await;

    assert!(cache.entries.lock().unwrap()[&id].refreshing);
    assert_eq!(cache.jobs.available_permits(), 0);
    assert_eq!(cache.entries.lock().unwrap()[&id].at, None);

    drop(permits);
}

#[tokio::test]
async fn expired_counts_stay_visible_while_refreshing() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    measured(&world, &record, Some(0)).await;
    tokio::time::sleep(STATUS_FRESH_FOR).await;

    let status = world
        .ctx
        .statuses
        .snapshot(vec![record], &world.ctx.sizes)
        .remove(0);

    assert_eq!((status.uncommitted, status.unpushed), (Some(0), Some(0)));
}

#[tokio::test]
async fn a_measured_folder_reports_when_its_files_last_changed() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        world
            .ctx
            .statuses
            .snapshot(vec![record.clone()], &world.ctx.sizes)[0]
            .last_file_change,
        None
    );

    tokio::time::timeout(Duration::from_secs(20), async {
        while world.ctx.sizes.changed(&record.path).is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    let status = world
        .ctx
        .statuses
        .snapshot(vec![record], &world.ctx.sizes)
        .remove(0);

    assert!(status.last_file_change.is_some());
}
