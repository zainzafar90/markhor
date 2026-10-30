#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_server::{Adapters, ServerConfig, StartError, start_server};
use rusqlite::Connection;

use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;

const DATABASE: &str = "markhor.sqlite3";

fn refused(conn: &Connection, sql: &str, reason: &str) {
    let error = conn.execute_batch(sql).expect_err(sql).to_string();

    assert!(error.contains(reason), "{sql}: {error}");
}

#[tokio::test]
async fn journal_receipts_and_seq_are_guarded_by_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "guarded").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;
    server.stop();

    let conn = Connection::open(dir.path().join(DATABASE)).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    let head: i64 = conn
        .query_row("SELECT MAX(seq) FROM journal", [], |row| row.get(0))
        .unwrap();

    assert_eq!(mode, "wal");
    refused(
        &conn,
        "UPDATE receipts SET text = 'edited'",
        "receipts are immutable",
    );
    refused(&conn, "DELETE FROM receipts", "receipts are immutable");
    refused(
        &conn,
        "UPDATE journal SET type = 'x'",
        "journal is append-only",
    );
    refused(&conn, "DELETE FROM journal", "journal is append-only");
    refused(
        &conn,
        &format!(
            "INSERT INTO journal (seq, generation, conversation_id, type, envelope)
             VALUES ({}, 1, 'c', 'x', '{{}}')",
            head + 2
        ),
        "gapless",
    );
}

#[tokio::test]
async fn a_foreign_database_is_refused_and_left_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(DATABASE);

    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE notes (body TEXT); INSERT INTO notes VALUES ('mine');")
        .unwrap();

    let before = std::fs::read(&path).unwrap();
    let barriers = Barriers::new();
    let config = ServerConfig {
        bind: "127.0.0.1:0".parse().unwrap(),
        data_dir: dir.path().to_path_buf(),
        web_dir: None,
        dev_origins: Vec::new(),
        adapters: Adapters::new(vec![(
            Harness::Fake,
            FakeAdapter::new(barriers.clone()) as _,
        )])
        .unwrap(),
        barriers,
        reconcile_timeout: markhor_server::RECONCILE_TIMEOUT,
        roots: markhor_server::WorkspaceRoots::resolve(dir.path(), None).unwrap(),
        terminal: markhor_server::TerminalConfig::from_process(false),
        agent_cli: markhor_server::AgentCliConfig::from_process(),
    };
    let result = start_server(config).await;

    assert!(
        matches!(result, Err(StartError::Store(_))),
        "foreign database must be refused"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "file bytes unchanged"
    );
    assert!(
        !dir.path().join(format!("{DATABASE}-wal")).exists(),
        "no WAL created"
    );
}
