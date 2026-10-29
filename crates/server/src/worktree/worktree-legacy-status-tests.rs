#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::worktree::move_test_world::world;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn legacy_one_shot_status_resolves_real_counts() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    std::fs::write(world.folder.join("dirty"), "pending").unwrap();

    let pending = world.ctx.statuses.snapshot(vec![record], &world.ctx.sizes);
    let ready = super::complete_statuses(&world.ctx, pending).await;

    assert_eq!(
        (ready[0].uncommitted, ready[0].unpushed),
        (Some(1), Some(0))
    );
}
