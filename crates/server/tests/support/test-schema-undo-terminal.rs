use rusqlite::Connection;

/* v33: no terminal groups */
pub fn undo_v34(conn: &Connection) {
    conn.execute_batch(
        "DROP TABLE terminal_groups;
         UPDATE environment SET schema_version = 33;",
    )
    .unwrap();
}
