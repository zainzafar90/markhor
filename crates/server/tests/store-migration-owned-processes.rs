#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::{AdapterNote, Recorded};
use markhor_server::{SCHEMA_VERSION, V_OWNED_PROCESSES};
use rusqlite::{Connection, params};
use support::flow::create_conversation;
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

fn count(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn tables(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare(
            "SELECT name FROM sqlite_schema WHERE type = 'table' AND name IN
             ('owned_processes', 'shared_processes', 'terminal_groups') ORDER BY name",
        )
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn marker(conn: &Connection, group: u32) -> String {
    conn.query_row(
        "SELECT start_marker FROM shared_processes WHERE process_group = ?1",
        [group],
        |row| row.get(0),
    )
    .unwrap()
}

async fn exited(child: &mut Child) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);

    while Instant::now() < deadline {
        if child.try_wait().unwrap().is_some() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

fn sleeper() -> Child {
    Command::new("sleep")
        .arg("60")
        .process_group(0)
        .spawn()
        .unwrap()
}

/* v64 rows: one shared, one shell, one script */
fn spread_to_v64_stores(conn: &Connection, shell: u32, script: u32, chat: &str) {
    let (shell_marker, script_marker) = (marker(conn, shell), marker(conn, script));

    conn.execute(
        "DELETE FROM shared_processes WHERE process_group IN (?1, ?2)",
        [shell, script],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO terminal_groups (process_group, start_marker) VALUES (?1, ?2)",
        params![shell, shell_marker],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO script_runs (run_id, conversation_id, name, command, trigger, status,
             process_group, start_marker, started_at)
         VALUES ('crashed', ?1, 'dev', 'sleep', 'manual', 'running', ?2, ?3, 'now')",
        params![chat, script, script_marker],
    )
    .unwrap();
}

#[tokio::test]
async fn groups_in_all_three_v64_stores_move_to_one_table_and_boot_stops_each() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let mut children = [sleeper(), sleeper(), sleeper()];
    let server = TestServer::start(dir.path(), adapter.clone());
    let chat = create_conversation(&server.client()).await;

    for child in &children {
        let (receipt, acknowledged) = Recorded::pair();
        let note = AdapterNote::SharedProcess {
            process_group: child.id(),
            recorded: receipt,
        };

        assert!(adapter.notes.send(note).await);
        assert_eq!(acknowledged.await, Ok(Ok(())), "recording is acknowledged");
    }

    server.stop();

    for child in &mut children {
        assert!(
            child.try_wait().unwrap().is_none(),
            "stop ended an owned group"
        );
    }

    let conn = database(dir.path());

    assert_eq!(count(&conn, "SELECT COUNT(*) FROM owned_processes"), 3);
    undo_to(&conn, V_OWNED_PROCESSES - 1);
    assert_eq!(tables(&conn), ["shared_processes", "terminal_groups"]);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM shared_processes"), 3);

    spread_to_v64_stores(&conn, children[1].id(), children[2].id(), &chat.to_string());
    drop(conn);

    let _server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    for child in &mut children {
        assert!(exited(child).await, "boot left an owned group running");
    }

    let conn = database(dir.path());

    assert_eq!(
        count(&conn, "SELECT schema_version FROM environment"),
        SCHEMA_VERSION
    );
    assert_eq!(tables(&conn), ["owned_processes"]);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM owned_processes"), 0);
}

fn shape(conn: &Connection) -> Vec<(String, String, String)> {
    let mut statement = conn
        .prepare(
            "SELECT m.name, p.name, p.type || ' ' || p.\"notnull\" || ' ' || p.pk
             FROM sqlite_schema m, pragma_table_info(m.name) p
             WHERE m.name IN ('owned_processes', 'script_runs') ORDER BY m.name, p.cid",
        )
        .unwrap();

    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn a_migrated_database_has_the_same_owned_table_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    undo_to(&database(old.path()), V_OWNED_PROCESSES - 1);
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    let migrated = shape(&database(old.path()));

    assert_eq!(migrated, shape(&database(fresh.path())));
    assert!(
        !migrated
            .iter()
            .any(|(table, column, _)| table == "script_runs" && column == "start_marker")
    );
}
