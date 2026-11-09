use markhor_server::V_NAME_BYTES;
use rusqlite::Connection;

/* the version before: no name byte columns */
pub fn undo_name_bytes(conn: &Connection) {
    crate::support::schema_undo_run_spawns::undo_run_spawns(conn);

    conn.execute_batch(&format!(
        "ALTER TABLE checkpoint_files DROP COLUMN path_bytes;
         ALTER TABLE checkpoint_files DROP COLUMN from_path_bytes;
         ALTER TABLE checkpoint_restore_paths DROP COLUMN path_bytes;
         UPDATE environment SET schema_version = {};",
        V_NAME_BYTES - 1
    ))
    .unwrap();
}
