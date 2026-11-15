#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn has_columns(conn: &rusqlite::Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('conversations')
         WHERE name IN ('last_model_at', 'context_tokens')",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn a_v75_database_gains_both_columns() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 75);
    assert_eq!(has_columns(&conn), 0);
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 77);
    assert_eq!(has_columns(&conn), 2);
}

#[test]
fn a_new_database_has_both_columns() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(has_columns(&database(dir.path())), 2);
}

#[test]
fn undoing_the_version_removes_both_columns() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_steps::undo_to(&conn, 75);

    assert_eq!(has_columns(&conn), 0);
}

#[tokio::test]
async fn upgrading_fills_the_reading_from_the_journal_for_chats_that_ran() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "hello").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    server.stop();

    let read = |conn: &rusqlite::Connection| -> (Option<String>, Option<i64>) {
        conn.query_row(
            "SELECT last_model_at, context_tokens FROM conversations",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap()
    };
    let live = read(&database(dir.path()));

    assert!(live.0.is_some() && live.1.is_some(), "{live:?}");

    support::schema_undo_steps::undo_to(&database(dir.path()), 75);
    TestServer::start(dir.path(), adapter).stop();

    assert_eq!(read(&database(dir.path())), live);
}
