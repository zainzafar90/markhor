use markhor_server::V_RUN_END_SEQ;
use rusqlite::Connection;

/* back to before the run end column */
pub fn undo_run_end_seq(conn: &Connection) {
    crate::support::schema_undo_session_owners::undo_session_owners(conn);

    conn.execute_batch(&format!(
        "ALTER TABLE conversations DROP COLUMN last_run_end_seq;
         UPDATE environment SET schema_version = {};",
        V_RUN_END_SEQ - 1
    ))
    .unwrap();
}
