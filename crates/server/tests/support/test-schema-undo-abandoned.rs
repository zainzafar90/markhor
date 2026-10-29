use rusqlite::Connection;

/* v47: no abandoned commands */
pub fn undo_v48(conn: &Connection) {
    conn.execute_batch(
        "DROP TABLE abandoned_commands;
         UPDATE environment SET schema_version = 47;",
    )
    .unwrap();
}
