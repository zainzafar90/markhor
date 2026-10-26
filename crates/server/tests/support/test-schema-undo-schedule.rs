use rusqlite::Connection;

/* v33: no scheduled tasks or runs */
pub fn undo_v34(conn: &Connection) {
    crate::support::schema_undo_terminal::undo_v35(conn);
    conn.execute_batch(
        "DROP TABLE schedule_runs;
         DROP TABLE schedule_tasks;
         UPDATE environment SET schema_version = 33;",
    )
    .unwrap();
}
