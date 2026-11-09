#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('projects')")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_v57_database_gains_project_defaults_and_keeps_its_projects() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    conn.execute(
        "INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at)
         VALUES ('p', 'site', '/tmp/site', 'fake', 'now', 'now')",
        [],
    )
    .unwrap();
    support::schema_undo_project_defaults::undo_project_defaults(&conn);
    assert!(!columns(&conn).contains(&"default_account_id".to_owned()));
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let kept: (String, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT name, default_acp_agent, default_account_id FROM projects WHERE project_id = 'p'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(kept, ("site".to_owned(), None, None));
}

#[test]
fn a_migrated_database_has_the_same_shape_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_project_defaults::undo_project_defaults(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        columns(&database(old.path())),
        columns(&database(fresh.path()))
    );
    assert!(columns(&database(fresh.path())).ends_with(&[
        "default_acp_agent".to_owned(),
        "default_account_id".to_owned()
    ]));
}
