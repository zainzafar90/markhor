use rusqlite::Connection;

/* v24: no promoted steer run, no shared servers */
const BACK_TO_V24: &str = "
ALTER TABLE command_states DROP COLUMN steer_run_id;
DROP TABLE shared_processes;
UPDATE environment SET schema_version = 24;
";

pub fn undo_v25(conn: &Connection) {
    conn.execute_batch(BACK_TO_V24).unwrap();
}
