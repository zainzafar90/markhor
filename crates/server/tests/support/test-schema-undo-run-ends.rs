use rusqlite::Connection;

/* v46: no run-end index */
pub fn undo_v47(conn: &Connection) {
    crate::support::schema_undo_abandoned::undo_v48(conn);
    conn.execute_batch(
        "DROP INDEX blocks_run_ends;
         UPDATE environment SET schema_version = 46;",
    )
    .unwrap();
}
