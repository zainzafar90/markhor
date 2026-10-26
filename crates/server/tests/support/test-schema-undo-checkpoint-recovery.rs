use rusqlite::Connection;

pub fn undo_v31(conn: &Connection) {
    crate::support::schema_undo_rewind_settlement::undo_v32(conn);

    let undoing: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM checkpoint_restores WHERE state = 'undoing'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(undoing, 0, "finish undo before downgrading the fixture");

    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(
        "UPDATE sqlite_schema SET sql = replace(sql, '''started'', ''undoing'',', '''started'',')
         WHERE name = 'checkpoint_restores';
         UPDATE environment SET schema_version = 30;",
    )
    .unwrap();
    conn.pragma_update(None, "schema_version", version + 1)
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
}
