#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::adapter::AdapterNote;
use zenro_server::SCHEMA_VERSION;

fn rows(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM shared_processes", [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn key_columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('shared_processes') WHERE pk > 0 ORDER BY pk")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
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
    let note = AdapterNote::SharedProcess {
        process_group: shared.id(),
    };

    assert!(adapter.notes.send(note).await);

    let deadline = Instant::now() + Duration::from_secs(10);

    while rows(&database(dir.path())) == 0 {
        assert!(Instant::now() < deadline, "shared server never recorded");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    server.stop();

    let conn = database(dir.path());

    assert_eq!(key_columns(&conn), ["process_group", "start_marker"]);
    support::schema_undo_shared_owner::undo_v43(&conn);
    assert_eq!(key_columns(&conn), ["harness"]);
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
    assert_eq!(key_columns(&conn), ["process_group", "start_marker"]);
    /* only a row that survived the rebuild lets boot stop it */
    let deadline = Instant::now() + Duration::from_secs(10);

    while shared.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "row lost in the upgrade");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
