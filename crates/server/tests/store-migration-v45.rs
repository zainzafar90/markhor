#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use serde_json::json;
use support::recovery::database;
use support::server::TestServer;

fn table_exists(conn: &rusqlite::Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = ?1",
        [name],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[tokio::test]
async fn upgrading_v44_adds_worktree_settings_and_they_work() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    support::schema_undo_worktree_settings::undo_v45(&conn);
    assert!(!table_exists(&conn, "worktree_settings"));
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let saved = client
        .post(
            "/v1/settings/worktrees",
            &json!({ "worktree_branch_prefix": "team/" }),
        )
        .await;

    assert_eq!(saved.status, 200, "{}", saved.body);
    server.stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(table_exists(&conn, "worktree_setup_steps"));
}
