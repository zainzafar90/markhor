use markhor_server::V_OWN_MCP;
use rusqlite::Connection;

pub fn undo_own_mcp(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE project_agent_tools DROP COLUMN own_mcp_enabled;
         UPDATE environment SET schema_version = {};",
        V_OWN_MCP - 1
    ))
    .unwrap();
}
