use markhor_server::V_RUN_RETRIES;
use rusqlite::Connection;

/* back to the version before run retries */
pub fn undo_run_retries(conn: &Connection) {
    conn.execute_batch(&format!(
        "DROP TABLE run_retries;
         UPDATE environment SET schema_version = {};",
        V_RUN_RETRIES - 1
    ))
    .unwrap();
}
