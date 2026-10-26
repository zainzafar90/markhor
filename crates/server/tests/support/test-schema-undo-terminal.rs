use rusqlite::Connection;

/* v34: no terminal groups */
pub fn undo_v35(conn: &Connection) {
    crate::support::schema_undo_groups::undo_v36(conn);
    conn.execute_batch(
        "DROP TABLE terminal_groups;
         UPDATE environment SET schema_version = 34;",
    )
    .unwrap();
}
