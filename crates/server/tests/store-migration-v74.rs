#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::recovery::database;
use support::server::TestServer;

#[test]
fn a_v73_database_turns_every_show_switch_on_and_keeps_the_tools_switch() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 73);
    conn.execute(
        "INSERT INTO project_agent_tools (project_id, enabled, show_enabled) VALUES ('a', 1, 0)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO project_agent_tools (project_id, enabled) VALUES ('b', 0)",
        [],
    )
    .unwrap();
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let rows: Vec<(String, bool, bool)> = conn
        .prepare("SELECT project_id, enabled, show_enabled FROM project_agent_tools ORDER BY 1")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(
        rows,
        vec![("a".to_owned(), true, true), ("b".to_owned(), false, true)]
    );
}

#[test]
fn a_new_database_inserts_a_row_with_show_on() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    conn.execute(
        "INSERT INTO project_agent_tools (project_id, enabled) VALUES ('p', 0)",
        [],
    )
    .unwrap();

    let show: bool = conn
        .query_row(
            "SELECT show_enabled FROM project_agent_tools WHERE project_id = 'p'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert!(show);
}
