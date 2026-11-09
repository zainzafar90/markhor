use markhor_server::V_RUN_SPAWNS;
use rusqlite::Connection;

/* back to the version before run spawns */
pub fn undo_run_spawns(conn: &Connection) {
    conn.execute_batch(&format!(
        "DROP TABLE run_spawns;
         UPDATE environment SET schema_version = {};",
        V_RUN_SPAWNS - 1
    ))
    .unwrap();
}
