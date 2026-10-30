#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn table_count(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table'
         AND name IN ('project_agent_tools', 'agent_creations')",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

#[tokio::test]
async fn upgrading_v36_adds_the_agent_tool_tables_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    support::bookmark::chat_with_turns(&server.client(), 1).await;
    server.stop();

    let conn = database(dir.path());

    assert_eq!(table_count(&conn), 2);
    support::schema_undo_agent_mcp::undo_v37(&conn);
    assert_eq!(table_count(&conn), 0);
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());
    let (version, chats): (i64, i64) = conn
        .query_row(
            "SELECT schema_version, (SELECT COUNT(*) FROM conversations) FROM environment",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, chats), (SCHEMA_VERSION, 1));
    assert_eq!(table_count(&conn), 2);
    server.stop();
}

#[tokio::test]
async fn a_new_project_has_no_agent_tool_row_so_the_feature_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM project_agent_tools", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(rows, 0);
}

#[tokio::test]
async fn a_creation_row_needs_a_known_kind() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let insert = |kind: &str| {
        conn.execute(
            "INSERT INTO agent_creations (result_id, parent_conversation_id, kind, created_at)
             VALUES (hex(randomblob(8)), 'p', ?1, 1)",
            [kind],
        )
    };

    assert!(insert("chat").is_ok());
    assert!(insert("terminal").is_err());
}
