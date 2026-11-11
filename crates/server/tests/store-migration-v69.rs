#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

const ACCOUNT: &str = "0198a000-0000-7000-8000-000000000001";

fn tables(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare(
            "SELECT name FROM sqlite_schema WHERE type = 'table'
             AND name IN ('usage_limits', 'account_limits', 'agent_limits') ORDER BY name",
        )
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn rows(conn: &Connection) -> Vec<(String, String, String)> {
    let mut statement = conn
        .prepare(
            "SELECT harness, account_id, limits FROM agent_limits ORDER BY harness, account_id",
        )
        .unwrap();

    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn a_v68_database_merges_both_limits_tables_and_stays_merged() {
    let dir = tempfile::tempdir().unwrap();
    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    support::schema_undo_steps::undo_to(&conn, 68);
    assert_eq!(tables(&conn), ["account_limits", "usage_limits"]);
    conn.execute(
        "INSERT INTO accounts (account_id, harness, label, folder, created_at)
         VALUES (?1, 'codex', 'work', '/accounts/work', 'now')",
        [ACCOUNT],
    )
    .unwrap();
    conn.execute_batch(&format!(
        "INSERT INTO usage_limits VALUES ('claude', 'default-claude');
         INSERT INTO usage_limits VALUES ('fake', 'default-fake');
         INSERT INTO account_limits VALUES ('{ACCOUNT}', 'work-limits');"
    ))
    .unwrap();
    drop(conn);

    for _ in 0..2 {
        TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

        let conn = database(dir.path());
        let version: i64 = conn
            .query_row("SELECT schema_version FROM environment", [], |row| {
                row.get(0)
            })
            .unwrap();

        assert_eq!(version, SCHEMA_VERSION);
        assert_eq!(tables(&conn), ["agent_limits"]);
        assert_eq!(
            rows(&conn),
            [
                ("claude".into(), "".into(), "default-claude".into()),
                ("codex".into(), ACCOUNT.into(), "work-limits".into()),
                ("fake".into(), "".into(), "default-fake".into()),
            ]
        );
    }
}
