#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::bookmark::chat_with_turns;
use support::flow::{send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn table_count(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = 'chat_sessions'",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn session_entry(conn: &Connection) -> (String, String, String, i64, bool) {
    conn.query_row(
        "SELECT harness, acp_agent, native_session_id, last_ordinal, stale FROM chat_sessions",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        },
    )
    .unwrap()
}

#[tokio::test]
async fn upgrading_v38_gives_a_chat_its_current_agents_session_as_its_entry() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    chat_with_turns(&server.client(), 2).await;
    server.stop();

    let conn = database(dir.path());
    let (reported, next_ordinal): (String, i64) = conn
        .query_row(
            "SELECT resume_session_id, next_ordinal FROM conversations",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(table_count(&conn), 1);
    support::schema_undo_steps::undo_to(&conn, 38);
    assert_eq!(table_count(&conn), 0);
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(
        session_entry(&conn),
        (
            "fake".to_owned(),
            String::new(),
            reported,
            next_ordinal - 1,
            false
        )
    );
}

#[tokio::test]
async fn a_chat_that_never_ran_has_no_session_entry_after_the_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    support::flow::create_conversation(&server.client()).await;
    server.stop();
    support::schema_undo_steps::undo_to(&database(dir.path()), 38);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let entries: i64 = database(dir.path())
        .query_row("SELECT COUNT(*) FROM chat_sessions", [], |row| row.get(0))
        .unwrap();

    assert_eq!(entries, 0);
}

#[tokio::test]
async fn an_upgraded_chat_resumes_the_same_native_session_on_its_next_turn() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, _) = chat_with_turns(&server.client(), 1).await;

    server.stop();

    let conn = database(dir.path());
    let reported: String = conn
        .query_row("SELECT resume_session_id FROM conversations", [], |row| {
            row.get(0)
        })
        .unwrap();

    support::schema_undo_steps::undo_to(&conn, 38);
    drop(conn);

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let next = send_new(&client, chat, "after the upgrade").await;

    wait_status(&client, chat, next, CommandStatus::Completed).await;

    let starts = adapter.starts();

    assert_eq!(starts.len(), 1);
    assert!(starts[0].resume);
    assert_eq!(starts[0].native_session_id.0, reported);
    server.stop();
}
