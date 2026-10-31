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

#[tokio::test]
async fn upgrading_v45_adds_durable_move_intents() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("markhor.sqlite3");
    let store = crate::store::handle::Store::open(&path).await.unwrap();

    drop(store);

    let conn = rusqlite::Connection::open(&path).unwrap();

    conn.execute_batch(
        "DROP TABLE abandoned_commands;
         DROP INDEX blocks_run_ends;
         DROP TABLE pending_worktree_moves;
         UPDATE environment SET schema_version = 45;",
    )
    .unwrap();
    drop(conn);

    let store = crate::store::handle::Store::open(&path).await.unwrap();
    let version = store
        .read(|conn| {
            let version: i64 =
                conn.query_row("SELECT schema_version FROM environment", [], |row| {
                    row.get(0)
                })?;
            let pending: i64 =
                conn.query_row("SELECT COUNT(*) FROM pending_worktree_moves", [], |row| {
                    row.get(0)
                })?;

            assert_eq!(pending, 0);

            Ok(version)
        })
        .await
        .unwrap();

    assert_eq!(version, crate::store::schema::SCHEMA_VERSION);
}
