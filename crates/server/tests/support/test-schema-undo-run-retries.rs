use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;

/* back to the version before run retries */
pub fn undo_run_retries(conn: &Connection) {
    conn.execute_batch(&format!(
        "DROP TABLE run_retries;
         UPDATE environment SET schema_version = {};",
        SCHEMA_VERSION - 1
    ))
    .unwrap();
}
