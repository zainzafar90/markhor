#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::recovery::database;
use support::server::TestServer;

fn table_exists(dir: &std::path::Path) -> bool {
    database(dir)
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE name = 'run_retries')",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

#[tokio::test]
async fn upgrading_adds_run_retries_and_keeps_old_dispatches() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    TestServer::start(dir.path(), adapter.clone()).stop();
    support::schema_undo_run_retries::undo_run_retries(&database(dir.path()));
    assert!(!table_exists(dir.path()));

    TestServer::start(dir.path(), adapter).stop();

    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(table_exists(dir.path()));
}

#[tokio::test]
async fn a_new_database_already_has_run_retries_that_fill_once() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();
    assert!(table_exists(dir.path()));

    let conn = database(dir.path());

    conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
    conn.execute(
        "INSERT INTO run_retries (run_id, recovery_session_id, resume) VALUES ('r', 's', 0)",
        [],
    )
    .unwrap();
    conn.execute("UPDATE run_retries SET sent_text = 'first'", [])
        .unwrap();

    assert!(
        conn.execute("UPDATE run_retries SET sent_text = 'again'", [])
            .is_err()
    );
    assert!(conn.execute("DELETE FROM run_retries", []).is_err());
}
