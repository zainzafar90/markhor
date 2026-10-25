use rusqlite::Connection;

/* v24: no checkpoint tables */
const BACK_TO_V24: &str = "
DROP TABLE checkpoint_restore_paths;
DROP TABLE checkpoint_restores;
DROP TABLE checkpoint_skips;
DROP TABLE checkpoint_files;
DROP TABLE checkpoints;
UPDATE environment SET schema_version = 24;
";

pub fn undo_v25(conn: &Connection) {
    conn.execute_batch(BACK_TO_V24).unwrap();
}
