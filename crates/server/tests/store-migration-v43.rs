#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::{AdapterNote, Recorded};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn rows(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM shared_processes", [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn key_columns(conn: &Connection, table: &str) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info(?1) WHERE pk > 0 ORDER BY pk")
        .unwrap();

    statement
        .query_map([table], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[tokio::test]
async fn upgrading_v42_keeps_the_recorded_server_and_keys_rows_by_process() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let mut shared = Command::new("sleep")
        .arg("60")
        .process_group(0)
        .spawn()
        .unwrap();
    let server = TestServer::start(dir.path(), adapter.clone());
    let (_, _) = support::bookmark::chat_with_turns(&server.client(), 1).await;
    let (receipt, acknowledged) = Recorded::pair();
    let note = AdapterNote::SharedProcess {
        process_group: shared.id(),
        recorded: receipt,
    };

    assert!(adapter.notes.send(note).await);
    assert_eq!(acknowledged.await, Ok(Ok(())), "recording is acknowledged");

    server.stop();

    let conn = database(dir.path());

    assert_eq!(
        key_columns(&conn, "owned_processes"),
        ["process_group", "start_marker"]
    );
    support::schema_undo_steps::undo_to(&conn, 42);
    assert_eq!(key_columns(&conn, "shared_processes"), ["harness"]);
    assert_eq!(rows(&conn), 1);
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
    assert_eq!(
        key_columns(&conn, "owned_processes"),
        ["process_group", "start_marker"]
    );
    /* only rebuild-surviving rows let boot stop it */
    let deadline = Instant::now() + Duration::from_secs(10);

    while shared.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "row lost in the upgrade");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
