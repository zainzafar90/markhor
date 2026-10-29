#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::worktree::move_state::{prepare, require_settled, transferred};
use crate::worktree::move_test_world::world;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn an_unresolved_move_cannot_be_overwritten_by_a_retry() {
    let world = world().await;
    let (chat, id) = (world.chat, world.id);
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let target = world.project.to_str().unwrap().to_owned();
    let (first, destination) = (record.clone(), target.clone());

    world
        .ctx
        .store
        .write(move |tx| {
            prepare(tx, chat, &first, &destination)?;
            transferred(tx, chat)
        })
        .await
        .unwrap();

    let retried = world
        .ctx
        .store
        .write(move |tx| prepare(tx, chat, &record, &target))
        .await;
    let blocked = world
        .ctx
        .store
        .read(move |conn| require_settled(conn, chat))
        .await;
    let ready = world
        .ctx
        .store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT transferred FROM pending_worktree_moves WHERE conversation_id = ?1",
                [chat.to_string()],
                |row| row.get::<_, bool>(0),
            )?)
        })
        .await
        .unwrap();

    assert!(retried.is_err());
    assert!(blocked.is_err());
    assert!(ready, "the original completed transfer intent survives");
}
