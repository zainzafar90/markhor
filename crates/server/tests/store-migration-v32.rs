#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::bookmark::chat_with_turns;
use support::recovery::database;
use support::server::TestServer;

#[tokio::test]
async fn an_existing_file_rewind_undo_remains_atomic_after_upgrading_v31() {
    use markhor_contract::ids::CommandId;
    use support::checkpoint::{rig, two_turns};
    use support::flow::page;
    use support::rewind::{rewind, shown, undo, user_rows};

    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let target = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| block.command_id.is_some())
        .min_by_key(|block| block.ordinal)
        .unwrap()
        .block_id
        .0;
    let id = CommandId::new_v7();
    let expected = shown(&rig.client, rig.chat).await;

    assert_eq!(
        rewind(
            &rig.client,
            rig.chat,
            id,
            &target,
            expected,
            Some(vec!["README.md"])
        )
        .await
        .status,
        200
    );

    let chat = rig.chat;

    rig.server.stop();
    support::schema_undo_rewind_settlement::undo_v32(&database(dir.path()));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let reply = undo(&server.client(), chat, &id.to_string()).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let rows = user_rows(&server.client(), chat).await;

    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter().all(|row| !row.1),
        "upgraded file undo must restore the chat too"
    );
    server.stop();
}

#[tokio::test]
async fn upgrading_v31_keeps_dispatch_facts_and_adds_atomic_rewind_settlement() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    chat_with_turns(&server.client(), 1).await;
    server.stop();

    let conn = database(dir.path());
    let columns: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('checkpoint_restores') WHERE name = 'rewind'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(columns, 1);
    support::schema_undo_rewind_settlement::undo_v32(&conn);
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());
    let (version, dispatches): (i64, i64) = conn
        .query_row(
            "SELECT schema_version, (SELECT COUNT(*) FROM run_dispatches) FROM environment",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(dispatches, 1);
    assert_eq!(conn.query_row::<i64, _, _>("SELECT COUNT(*) FROM pragma_table_info('run_dispatches') WHERE name = 'recovery_session_id'", [], |row| row.get(0)).unwrap(), 1);
    assert_eq!(
        conn.query_row::<i64, _, _>("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .unwrap(),
        0
    );
    server.stop();
}
