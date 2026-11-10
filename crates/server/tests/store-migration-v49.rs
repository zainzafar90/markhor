#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn insert_chat(conn: &Connection, id: &str, harness: &str) -> bool {
    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, native_session_id,
             last_activity_at, harness)
         VALUES (?1, 't', '/', 'default', 'n', '2026-10-30T00:00:00Z', ?2)",
        [id, harness],
    )
    .is_ok()
}

#[tokio::test]
async fn upgrading_v48_lets_both_tables_name_cursor() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 48);
    assert!(!insert_chat(&conn, "before", "cursor"), "v48 refuses it");
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let projects: String = conn
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE name = 'projects'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(insert_chat(&conn, "after", "cursor"));
    assert!(!insert_chat(&conn, "bad", "gpt"));
    assert!(projects.contains("'cursor'"), "{projects}");
}

#[tokio::test]
async fn a_new_database_already_accepts_cursor() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    assert!(insert_chat(&database(dir.path()), "fresh", "cursor"));
}
