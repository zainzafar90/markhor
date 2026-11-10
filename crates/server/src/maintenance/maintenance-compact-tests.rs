#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use rusqlite::Connection;

use crate::maintenance::compact::compact_database;
use crate::store::lock::lock_data_dir;
use crate::store::open::{DATABASE_FILE, open_writer};

fn bloated(dir: &Path) -> Connection {
    let (conn, _) = open_writer(&dir.join(DATABASE_FILE)).unwrap();

    conn.execute_batch(
        "CREATE TABLE junk (x BLOB);
         INSERT INTO junk VALUES (zeroblob(3000000));
         DROP TABLE junk;",
    )
    .unwrap();

    conn
}

#[test]
fn compaction_shrinks_a_bloated_store_and_leaves_no_log() {
    let dir = tempfile::tempdir().unwrap();

    drop(bloated(dir.path()));

    let report = compact_database(dir.path()).unwrap();

    assert!(report.after < report.before, "{report:?}");
    assert!(report.before - report.after > 2_000_000, "{report:?}");
    assert_eq!(
        std::fs::metadata(dir.path().join("markhor.sqlite3-wal"))
            .map(|meta| meta.len())
            .unwrap_or(0),
        0
    );
}

#[test]
fn a_run_marked_active_refuses_and_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let conn = bloated(dir.path());

    conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
    conn.execute(
        "INSERT INTO command_states (command_id, conversation_id, queue_position, status)
         VALUES ('c1', 'k1', 1, 'running')",
        [],
    )
    .unwrap();
    drop(conn);

    let error = compact_database(dir.path()).unwrap_err();

    assert!(
        error.contains("1 run(s) are still marked active"),
        "{error}"
    );
}

#[test]
fn a_running_server_refuses_with_a_stop_hint() {
    let dir = tempfile::tempdir().unwrap();

    drop(bloated(dir.path()));

    let _lock = lock_data_dir(dir.path()).unwrap();
    let error = compact_database(dir.path()).unwrap_err();

    assert!(
        error.contains("stop that server before compacting"),
        "{error}"
    );
}

#[test]
fn a_folder_without_a_database_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let error = compact_database(dir.path()).unwrap_err();

    assert!(error.contains("no markhor database"), "{error}");
}

#[test]
fn a_foreign_sqlite_file_is_refused_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(DATABASE_FILE);

    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE other (x)")
        .unwrap();

    let error = compact_database(dir.path()).unwrap_err();

    assert!(error.contains("not a markhor database"), "{error}");
}
