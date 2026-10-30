#![allow(clippy::unwrap_used, clippy::expect_used)]

use rusqlite::Connection;

use crate::store::open::open_writer;

fn exists(conn: &Connection, kind: &str, name: &str) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = ?1 AND name = ?2",
        [kind, name],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[test]
fn a_failed_upgrade_rolls_back_every_step_and_keeps_the_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("markhor.sqlite3");

    drop(open_writer(&path).unwrap());

    let conn = Connection::open(&path).unwrap();

    /* v46 shape plus a table v48 cannot create over */
    conn.execute_batch(
        "DROP TABLE abandoned_commands;
         DROP INDEX blocks_run_ends;
         UPDATE environment SET schema_version = 46;
         CREATE TABLE abandoned_commands (blocker TEXT);",
    )
    .unwrap();
    drop(conn);

    assert!(open_writer(&path).is_err());

    let conn = Connection::open(&path).unwrap();
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, 46);
    assert!(
        !exists(&conn, "index", "blocks_run_ends"),
        "the v47 step was rolled back"
    );
}
