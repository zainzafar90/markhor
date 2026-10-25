use rusqlite::Connection;

/* v25: no checkpoint tables */
const BACK_TO_V25: &str = "
DROP TABLE checkpoint_restore_paths;
DROP TABLE checkpoint_restores;
DROP TABLE checkpoint_skips;
DROP TABLE checkpoint_files;
DROP TABLE checkpoints;
UPDATE environment SET schema_version = 25;
";

pub fn undo_v26(conn: &Connection) {
    conn.execute_batch(BACK_TO_V25).unwrap();
}
