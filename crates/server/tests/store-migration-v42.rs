#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn has_operation_column(conn: &Connection) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('schedule_runs') WHERE name = 'operation_id'",
        [],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[tokio::test]
async fn upgrading_v41_adds_the_run_operation_id_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _) = support::bookmark::chat_with_turns(&server.client(), 1).await;

    server.stop();

    let conn = database(dir.path());

    assert!(has_operation_column(&conn));
    support::schema_undo_schedule_operation::undo_v42(&conn);
    assert!(!has_operation_column(&conn));
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let (version, chats): (i64, i64) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment), (SELECT COUNT(*) FROM conversations)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, chats), (SCHEMA_VERSION, 1));
    assert!(has_operation_column(&conn));
}

#[tokio::test]
async fn undo_refuses_same_second_runs_before_changing_the_schema_or_losing_rows() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE environment (schema_version INTEGER);
         CREATE TABLE schedule_runs (run_id TEXT, task_id TEXT, due_at INTEGER,
             state TEXT, created_at INTEGER, operation_id TEXT);",
    )
    .unwrap();

    conn.execute("INSERT INTO environment VALUES (?1)", [SCHEMA_VERSION])
        .unwrap();

    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at, operation_id)
         VALUES ('first', 'task', 100, 'pending', 100, 'click-1'),
                ('second', 'task', 100, 'pending', 100, 'click-2');",
    )
    .unwrap();

    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        support::schema_undo_schedule_operation::undo_v42(&conn);
    }));
    let (version, runs): (i64, i64) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment), (SELECT COUNT(*) FROM schedule_runs)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert!(refused.is_err());
    assert_eq!(
        refused.unwrap_err().downcast_ref::<&str>(),
        Some(&"v41 cannot represent same-second runs")
    );
    assert_eq!((version, runs), (SCHEMA_VERSION, 2));
    assert!(has_operation_column(&conn));
}
