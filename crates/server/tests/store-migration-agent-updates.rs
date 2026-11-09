#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn has_table(conn: &Connection) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = 'agent_updates'",
        [],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[tokio::test]
async fn upgrading_the_version_before_adds_the_agent_updates_table_and_keeps_every_row() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = support::flow::create_conversation(&client).await;
    let command = support::flow::send_new(&client, chat, "keep me").await;

    support::flow::wait_status(&client, chat, command, CommandStatus::Completed).await;
    server.stop();

    let conn = database(dir.path());
    let tables = ["conversations", "receipts", "command_states", "blocks"];
    let before = tables.map(|table| count(&conn, table));

    assert!(before.iter().all(|rows| *rows > 0), "{before:?}");
    support::schema_undo_agent_updates::undo_v54(&conn);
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
    assert_eq!(before, tables.map(|table| count(&conn, table)));
}
