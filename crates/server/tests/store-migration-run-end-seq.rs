#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::binary::{markhor_cli, text};
use support::flow::{send_new, wait_status};
use support::outcome::completed_chat;
use support::recovery::database;
use support::server::TestServer;

fn newest_run_end(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT MAX(seq) FROM journal WHERE type = 'run.ended'",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn stored_run_end(conn: &Connection) -> Option<i64> {
    conn.query_row("SELECT last_run_end_seq FROM conversations", [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('conversations') ORDER BY cid")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn every_run_end_moves_the_chats_column_with_its_journal_row() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = completed_chat(&client).await;
    let first = stored_run_end(&database(dir.path()));
    let second = send_new(&client, chat, "again").await;

    wait_status(&client, chat, second, CommandStatus::Completed).await;
    server.stop();

    let conn = database(dir.path());

    assert!(first.is_some());
    assert_ne!(stored_run_end(&conn), first);
    assert_eq!(stored_run_end(&conn), Some(newest_run_end(&conn)));
}

#[tokio::test]
async fn an_older_chat_gets_its_run_end_backfilled() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    completed_chat(&server.client()).await;
    server.stop();

    let expected = newest_run_end(&database(dir.path()));

    support::schema_undo_run_end_seq::undo_run_end_seq(&database(dir.path()));
    assert!(!columns(&database(dir.path())).contains(&"last_run_end_seq".to_owned()));
    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(stored_run_end(&conn), Some(expected));
}

#[tokio::test]
async fn a_migrated_database_has_the_same_shape_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_run_end_seq::undo_run_end_seq(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    let mut migrated = columns(&database(old.path()));
    let mut created = columns(&database(fresh.path()));

    migrated.sort();
    created.sort();
    assert_eq!(migrated, created);
    assert!(created.contains(&"last_run_end_seq".to_owned()));
}

#[tokio::test]
async fn a_rebuild_restores_the_run_end_it_cleared() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    completed_chat(&server.client()).await;
    server.stop();

    let before = stored_run_end(&database(dir.path()));
    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(before.is_some());
    assert_eq!(stored_run_end(&database(dir.path())), before);
}
