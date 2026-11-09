#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('transfers')")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_v59_database_gains_a_move_account_and_keeps_its_moves() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    conn.execute(
        "INSERT INTO transfers (transfer_id, conversation_id, target_conversation_id, source,
             target, state, created_at, updated_at)
         VALUES ('t', 'c', 'd', '{}', '{}', 'committed', 'now', 'now')",
        [],
    )
    .unwrap();
    support::schema_undo_transfer_account::undo_transfer_account(&conn);
    assert!(!columns(&conn).contains(&"target_account".to_owned()));
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let kept: (String, Option<String>) = conn
        .query_row(
            "SELECT state, target_account FROM transfers WHERE transfer_id = 't'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(kept, ("committed".to_owned(), None));
}

#[test]
fn a_migrated_database_has_the_same_shape_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_transfer_account::undo_transfer_account(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        columns(&database(old.path())),
        columns(&database(fresh.path()))
    );
    assert!(columns(&database(fresh.path())).ends_with(&["target_account".to_owned()]));
}
