#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

const TABLES: [&str; 4] = [
    "transfers",
    "chat_moves",
    "transfer_inbox",
    "transfer_inbox_blocks",
];

fn present(conn: &Connection) -> usize {
    TABLES
        .iter()
        .filter(|name| {
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = ?1",
                [name],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
                == 1
        })
        .count()
}

#[tokio::test]
async fn upgrading_v40_adds_the_transfer_tables_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _) = support::bookmark::chat_with_turns(&server.client(), 1).await;

    server.stop();

    let conn = database(dir.path());

    assert_eq!(present(&conn), TABLES.len());
    support::schema_undo_transfer::undo_v41(&conn);
    assert_eq!(present(&conn), 0);
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let (version, chats): (i64, i64) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment), (SELECT COUNT(*) FROM conversations)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, chats), (SCHEMA_VERSION, 1));
    assert_eq!(present(&conn), TABLES.len());
}

#[tokio::test]
async fn a_chat_has_one_move_lock_so_two_transfers_cannot_hold_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, _) = support::bookmark::chat_with_turns(&server.client(), 1).await;

    server.stop();

    let conn = database(dir.path());
    let lock = |transfer: &str| {
        conn.execute(
            "INSERT INTO chat_moves (conversation_id, transfer_id, direction, stage, machine)
             VALUES (?1, ?2, 'to', 'moving', 'mac')",
            rusqlite::params![chat.to_string(), transfer],
        )
    };

    assert!(lock("a").is_ok());
    assert!(lock("b").is_err());
}
