use rusqlite::Connection;

/* v48: the harness checks do not list cursor */
pub fn undo_v49(conn: &Connection) {
    crate::support::schema_undo_name_bytes::undo_name_bytes(conn);

    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(
        "UPDATE sqlite_schema
         SET sql = replace(sql, '''acp'', ''cursor'', ''fake''', '''acp'', ''fake''')
         WHERE type = 'table' AND name IN ('conversations', 'projects');",
    )
    .unwrap();
    conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 1))
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
    conn.execute_batch("UPDATE environment SET schema_version = 48")
        .unwrap();
}
