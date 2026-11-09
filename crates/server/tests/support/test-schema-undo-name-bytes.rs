use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;

/* the version before: no name byte columns */
pub fn undo_name_bytes(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE checkpoint_files DROP COLUMN path_bytes;
         ALTER TABLE checkpoint_files DROP COLUMN from_path_bytes;
         ALTER TABLE checkpoint_restore_paths DROP COLUMN path_bytes;
         UPDATE environment SET schema_version = {};",
        SCHEMA_VERSION - 1
    ))
    .unwrap();
}
