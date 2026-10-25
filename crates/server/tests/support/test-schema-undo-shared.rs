use rusqlite::Connection;

/* v25: no promoted steer run, no shared servers */
const BACK_TO_V25: &str = "
ALTER TABLE command_states DROP COLUMN steer_run_id;
DROP TABLE shared_processes;
UPDATE environment SET schema_version = 25;
";

pub fn undo_v26(conn: &Connection) {
    conn.execute_batch(BACK_TO_V25).unwrap();
}
