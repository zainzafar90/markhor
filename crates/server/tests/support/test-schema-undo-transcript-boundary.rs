use markhor_server::V_TRANSCRIPT_BOUNDARY;
use rusqlite::Connection;

/* back to the version before transcript boundaries */
pub fn undo_transcript_boundary(conn: &Connection) {
    conn.execute_batch(&format!(
        "DROP TABLE run_transcript_boundaries;
         UPDATE environment SET schema_version = {};",
        V_TRANSCRIPT_BOUNDARY - 1
    ))
    .unwrap();
}
