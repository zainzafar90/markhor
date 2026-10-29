#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use crate::worktree::list::list_worktrees;
use crate::worktree::move_test_world::{git, world};
use crate::worktree::performance_tests::create;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn debug_list_budget_is_enforced_and_real_counts_arrive() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    for index in 0..500 {
        std::fs::write(
            world.project.join(format!("file-{index}")),
            vec![b'x'; 2_000],
        )
        .unwrap();
    }

    git(&world.project, &["add", "-A"]);
    git(&world.project, &["commit", "-qm", "representative files"]);
    git(&world.folder, &["reset", "--hard", "main"]);

    for _ in 0..19 {
        create(&world, record.project_id).await;
    }

    std::fs::write(world.folder.join("feature"), "done").unwrap();
    git(&world.folder, &["add", "feature"]);
    git(&world.folder, &["commit", "-qm", "feature"]);
    std::fs::write(world.folder.join("dirty"), "pending").unwrap();

    let started = Instant::now();
    let first = list_worktrees(&world.ctx, Some(record.project_id))
        .await
        .unwrap();
    let cold = started.elapsed();

    assert_eq!(first.worktrees.len(), 20);
    assert!(cold < Duration::from_secs(5), "cold {cold:?}");

    let counts = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            let list = list_worktrees(&world.ctx, Some(record.project_id))
                .await
                .unwrap();

            if list
                .worktrees
                .iter()
                .all(|row| row.uncommitted.is_some() && row.unpushed.is_some())
            {
                return list;
            }

            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    let row = counts
        .worktrees
        .iter()
        .find(|row| row.worktree.worktree_id == id)
        .unwrap();

    assert_eq!((row.uncommitted, row.unpushed), (Some(1), Some(1)));
    assert!(
        counts
            .worktrees
            .iter()
            .filter(|row| row.worktree.worktree_id != id)
            .all(|row| row.uncommitted == Some(0) && row.unpushed == Some(0))
    );

    let started = Instant::now();
    let warm = list_worktrees(&world.ctx, Some(record.project_id))
        .await
        .unwrap();
    let elapsed = started.elapsed();

    assert_eq!(warm.worktrees.len(), 20);
    assert!(elapsed < Duration::from_secs(5), "warm {elapsed:?}");
    println!(
        "DEBUG_WORKTREE_PERF worktrees=20 files=500 cold={cold:?} warm={elapsed:?} counts=1/1"
    );
}
