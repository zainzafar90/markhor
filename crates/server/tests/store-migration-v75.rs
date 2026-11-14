#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::recovery::database;
use support::server::TestServer;

fn own_mcp(conn: &rusqlite::Connection, project: &str) -> bool {
    conn.query_row(
        "SELECT own_mcp_enabled FROM project_agent_tools WHERE project_id = ?1",
        [project],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn a_v74_database_gets_the_own_servers_switch_off_for_every_project() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 74);
    conn.execute(
        "INSERT INTO project_agent_tools (project_id, enabled, show_enabled) VALUES ('a', 1, 1)",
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

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 76);
    assert!(!own_mcp(&conn, "a"));
}

#[test]
fn a_new_database_inserts_a_row_with_the_own_servers_switch_off() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    conn.execute(
        "INSERT INTO project_agent_tools (project_id, enabled) VALUES ('p', 0)",
        [],
    )
    .unwrap();

    assert!(!own_mcp(&conn, "p"));
}

#[test]
fn undoing_the_version_removes_the_column() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 74);

    let has: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info('project_agent_tools') WHERE name = 'own_mcp_enabled'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert!(!has);
}
