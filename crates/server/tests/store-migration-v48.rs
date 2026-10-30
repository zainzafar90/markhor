#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::recovery::database;
use support::server::TestServer;

fn has_table(conn: &rusqlite::Connection) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = 'abandoned_commands'",
        [],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[tokio::test]
async fn upgrading_v47_adds_the_abandoned_commands_table() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_abandoned::undo_v48(&conn);
    assert!(!has_table(&conn));
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(has_table(&conn));
}

fn count(conn: &rusqlite::Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[tokio::test]
async fn upgrading_a_populated_v47_keeps_every_row() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = support::flow::create_conversation(&client).await;
    let command = support::flow::send_new(&client, chat, "keep me").await;

    support::flow::wait_status(
        &client,
        chat,
        command,
        markhor_contract::command::CommandStatus::Completed,
    )
    .await;
    server.stop();

    let conn = database(dir.path());
    let before = [
        "conversations",
        "receipts",
        "command_states",
        "blocks",
        "journal",
    ]
    .map(|table| count(&conn, table));

    assert!(before.iter().all(|rows| *rows > 0), "{before:?}");
    support::schema_undo_abandoned::undo_v48(&conn);
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let after = [
        "conversations",
        "receipts",
        "command_states",
        "blocks",
        "journal",
    ]
    .map(|table| count(&conn, table));

    assert!(has_table(&conn));
    assert_eq!(before[..4], after[..4], "no row was lost");
    assert!(after[4] >= before[4]);
}
