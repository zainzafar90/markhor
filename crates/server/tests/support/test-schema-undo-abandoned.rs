use rusqlite::Connection;

/* v47: no abandoned commands */
pub fn undo_v48(conn: &Connection) {
    crate::support::schema_undo_cursor::undo_v49(conn);
    conn.execute_batch(
        "DROP TABLE abandoned_commands;
         UPDATE environment SET schema_version = 47;",
    )
    .unwrap();
}
