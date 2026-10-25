use rusqlite::Connection;

/* v26: no checkpoint tables */
const BACK_TO_V26: &str = "
DROP TABLE checkpoint_restore_paths;
DROP TABLE checkpoint_restores;
DROP TABLE checkpoint_skips;
DROP TABLE checkpoint_files;
DROP TABLE checkpoints;
UPDATE environment SET schema_version = 26;
";

pub fn undo_v27(conn: &Connection) {
    crate::support::schema_undo_merge_methods::undo_v28(conn);
    conn.execute_batch(BACK_TO_V26).unwrap();
}
