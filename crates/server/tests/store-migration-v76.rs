#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::recovery::database;
use support::server::TestServer;

fn has_columns(conn: &rusqlite::Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('conversations')
         WHERE name IN ('last_model_at', 'context_tokens')",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn a_v75_database_gains_both_columns_empty_for_existing_chats() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 75);
    assert_eq!(has_columns(&conn), 0);
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 76);
    assert_eq!(has_columns(&conn), 2);
}

#[test]
fn a_new_database_has_both_columns() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(has_columns(&database(dir.path())), 2);
}

#[test]
fn undoing_the_version_removes_both_columns() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 75);

    assert_eq!(has_columns(&conn), 0);
}
