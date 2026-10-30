#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn table_count(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table'
         AND name IN ('schedule_tasks', 'schedule_runs')",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn insert_task(conn: &Connection, enabled: i64, next_due: Option<i64>) -> rusqlite::Result<usize> {
    conn.execute(
        "INSERT INTO schedule_tasks (task_id, name, prompt, schedule, time_zone, target,
             enabled, created_by, anchor_at, next_due_at, catch_up_minutes, limit_guard_percent,
             created_at)
         VALUES ('t1', 'n', 'p', '{}', 'UTC', '{}', ?1, 'person', 0, ?2, 60, 95, 'now')",
        rusqlite::params![enabled, next_due],
    )
}

fn insert_run(conn: &Connection, state: &str, ended: Option<i64>) -> rusqlite::Result<usize> {
    conn.execute(
        "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at, ended_at)
         VALUES (hex(randomblob(8)), 't1', 100, ?1, 100, ?2)",
        rusqlite::params![state, ended],
    )
}

#[tokio::test]
async fn upgrading_v33_adds_the_schedule_tables_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    support::bookmark::chat_with_turns(&server.client(), 1).await;
    server.stop();

    let conn = database(dir.path());

    assert_eq!(table_count(&conn), 2);
    support::schema_undo_schedule::undo_v34(&conn);
    assert_eq!(table_count(&conn), 0);
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());
    let (version, chats): (i64, i64) = conn
        .query_row(
            "SELECT schema_version, (SELECT COUNT(*) FROM conversations) FROM environment",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, chats), (SCHEMA_VERSION, 1));
    assert_eq!(table_count(&conn), 2);
    server.stop();
}

#[tokio::test]
async fn a_second_run_for_the_same_due_time_is_refused_by_the_table() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    insert_task(&conn, 0, None).unwrap();
    insert_run(&conn, "pending", None).unwrap();

    let refused = insert_run(&conn, "pending", None);

    assert!(refused.unwrap_err().to_string().contains("UNIQUE"));
}

#[tokio::test]
async fn an_enabled_task_without_a_due_time_is_refused_by_the_table() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let refused = insert_task(&conn, 1, None);

    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("CHECK constraint")
    );
    assert!(insert_task(&conn, 1, Some(100)).is_ok());
}

#[tokio::test]
async fn a_run_cannot_end_without_an_end_time_or_end_early_with_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    insert_task(&conn, 0, None).unwrap();

    assert!(insert_run(&conn, "done", None).is_err());
    assert!(insert_run(&conn, "running", Some(200)).is_err());
    assert!(insert_run(&conn, "bogus", None).is_err());
}
