#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::bookmark::chat_with_turns;
use support::recovery::database;
use support::server::TestServer;

fn tables(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table'
         AND name IN ('accounts', 'account_limits')",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn session_columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('chat_sessions')")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn upgrading_v39_keeps_a_chats_session_entry_under_the_default_account() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    chat_with_turns(&server.client(), 2).await;
    server.stop();

    let conn = database(dir.path());
    let before: (String, i64) = conn
        .query_row(
            "SELECT native_session_id, last_ordinal FROM chat_sessions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(tables(&conn), 2);
    support::schema_undo_accounts::undo_v40(&conn);
    assert_eq!(tables(&conn), 0);
    assert!(!session_columns(&conn).contains(&"account_id".to_owned()));
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let after: (String, i64, String) = conn
        .query_row(
            "SELECT native_session_id, last_ordinal, account_id FROM chat_sessions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let chat_account: Option<String> = conn
        .query_row("SELECT account_id FROM conversations", [], |row| row.get(0))
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!((after.0, after.1), before);
    assert_eq!(after.2, "");
    assert_eq!(chat_account, None);
}

#[tokio::test]
async fn a_fresh_database_has_the_account_tables_and_the_account_in_the_session_key() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    assert_eq!(tables(&conn), 2);
    assert!(session_columns(&conn).contains(&"account_id".to_owned()));
}
