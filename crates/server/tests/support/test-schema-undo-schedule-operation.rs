use rusqlite::Connection;

/* v41: no operation id on runs */
pub fn undo_v42(conn: &Connection) {
    conn.execute_batch(
        "DROP INDEX schedule_runs_by_operation;
         ALTER TABLE schedule_runs DROP COLUMN operation_id;
         UPDATE environment SET schema_version = 41;",
    )
    .unwrap();
}
