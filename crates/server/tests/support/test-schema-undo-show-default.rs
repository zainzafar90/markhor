use markhor_server::V_SHOW_DEFAULT_ON;
use rusqlite::Connection;

/* the version before: new rows default to off */
pub fn undo_show_default_on(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE project_agent_tools DROP COLUMN show_enabled;
         ALTER TABLE project_agent_tools ADD COLUMN show_enabled
             INTEGER NOT NULL DEFAULT 0 CHECK (show_enabled IN (0, 1));
         UPDATE environment SET schema_version = {};",
        V_SHOW_DEFAULT_ON - 1
    ))
    .unwrap();
}
