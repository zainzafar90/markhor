use markhor_server::V_SHOW_ENABLED;
use rusqlite::Connection;

/* the version before: no show switch column */
pub fn undo_show_enabled(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE project_agent_tools DROP COLUMN show_enabled;
         UPDATE environment SET schema_version = {};",
        V_SHOW_ENABLED - 1
    ))
    .unwrap();
}
