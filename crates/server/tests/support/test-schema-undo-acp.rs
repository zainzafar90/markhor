use rusqlite::Connection;

/* v37: no acp harness and no agent column */
pub fn undo_v38(conn: &Connection) {
    crate::support::schema_undo_handoff::undo_v39(conn);
    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch("ALTER TABLE conversations DROP COLUMN acp_agent")
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(
        "UPDATE sqlite_schema
         SET sql = replace(sql, '''pi'', ''acp'', ''fake''', '''pi'', ''fake''')
         WHERE type = 'table' AND name IN ('conversations', 'projects');",
    )
    .unwrap();
    conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 1))
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
    conn.execute_batch("UPDATE environment SET schema_version = 37")
        .unwrap();
}
