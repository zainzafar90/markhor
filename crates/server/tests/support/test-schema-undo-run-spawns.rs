use markhor_server::V_RUN_SPAWNS;
use rusqlite::Connection;

/* back to the version before run spawns */
pub fn undo_run_spawns(conn: &Connection) {
    crate::support::schema_undo_name_bytes::undo_name_bytes(conn);

    conn.execute_batch(&format!(
        "DROP TABLE run_spawns;
         UPDATE environment SET schema_version = {};",
        V_RUN_SPAWNS - 1
    ))
    .unwrap();
}
