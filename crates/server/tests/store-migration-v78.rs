#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::recovery::database;
use support::server::TestServer;

fn columns(conn: &rusqlite::Connection) -> i64 {
    conn.query_row(
        "SELECT (SELECT COUNT(*) FROM pragma_table_info('server_settings')
                 WHERE name IN ('shelf_after', 'shelf_keep_open_prs'))
              + (SELECT COUNT(*) FROM pragma_table_info('conversations')
                 WHERE name = 'keep_on_deck')",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn a_v77_database_gains_the_columns_with_nothing_saved() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 77);
    assert_eq!(columns(&conn), 0);
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let saved: Option<String> = conn
        .query_row("SELECT shelf_after FROM server_settings", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 78);
    assert_eq!(columns(&conn), 3);
    assert_eq!(saved, None);
}

#[test]
fn a_new_database_has_all_three_columns() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(columns(&database(dir.path())), 3);
}

#[test]
fn undoing_the_version_removes_all_three_columns() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 77);

    assert_eq!(columns(&conn), 0);
}
