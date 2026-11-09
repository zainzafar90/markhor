#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::flow::create_conversation;
use support::recovery::database;
use support::server::TestServer;

fn columns(conn: &Connection, table: &str) -> Vec<String> {
    let mut statement = conn
        .prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn shapes(conn: &Connection) -> Vec<Vec<String>> {
    ["checkpoint_files", "checkpoint_restore_paths"]
        .map(|table| columns(conn, table))
        .to_vec()
}

#[tokio::test]
async fn a_v53_database_gains_name_bytes_and_keeps_its_rows() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let chat = create_conversation(&server.client()).await;

    server.stop();

    let conn = database(dir.path());

    conn.execute(
        "INSERT INTO checkpoint_files (run_id, conversation_id, path, kind) VALUES ('r', ?1, 'a.rs', 'added')",
        [chat.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO checkpoint_restores (restore_id, conversation_id, target_run_id, safety_tree,
             state, after_checkpoint, started_at) VALUES ('x', ?1, 'r', 't', 'done', 0, 'now')",
        [chat.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO checkpoint_restore_paths (restore_id, path) VALUES ('x', 'a.rs')",
        [],
    )
    .unwrap();
    support::schema_undo_name_bytes::undo_name_bytes(&conn);
    assert!(!columns(&conn, "checkpoint_files").contains(&"path_bytes".to_owned()));
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let kept: (String, Option<Vec<u8>>) = conn
        .query_row(
            "SELECT path, path_bytes FROM checkpoint_files WHERE run_id = 'r'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    let restored: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM checkpoint_restore_paths WHERE path = 'a.rs' AND path_bytes IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(kept, ("a.rs".to_owned(), None));
    assert_eq!(restored, 1);
}

#[tokio::test]
async fn a_migrated_database_has_the_same_shape_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_name_bytes::undo_name_bytes(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        shapes(&database(old.path())),
        shapes(&database(fresh.path()))
    );
    assert!(
        columns(&database(fresh.path()), "checkpoint_files")
            .ends_with(&["path_bytes".to_owned(), "from_path_bytes".to_owned()])
    );
}
