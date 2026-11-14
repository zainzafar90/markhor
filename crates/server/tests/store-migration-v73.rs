#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('server_settings')")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_v72_database_gains_the_switches_on_and_keeps_warm_settings() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 72);
    conn.execute("UPDATE server_settings SET warm_cap = 'five'", [])
        .unwrap();
    assert!(!columns(&conn).contains(&"show_background_claude".to_owned()));
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let kept: (String, i64, i64, i64) = conn
        .query_row(
            "SELECT warm_cap, show_background_claude, show_background_codex,
                    show_background_opencode FROM server_settings",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(kept, ("five".to_owned(), 1, 1, 1));
}

#[test]
fn a_migrated_database_has_the_same_settings_shape_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_steps::undo_to(&database(old.path()), 72);
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        columns(&database(old.path())),
        columns(&database(fresh.path()))
    );
}

#[test]
fn a_switch_rejects_values_other_than_zero_and_one() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let refused = conn.execute("UPDATE server_settings SET show_background_codex = 2", []);

    assert!(refused.is_err());
}
