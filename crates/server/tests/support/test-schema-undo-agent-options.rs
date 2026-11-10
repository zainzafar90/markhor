use markhor_server::V_AGENT_OPTIONS;
use rusqlite::Connection;

/* the version before: chats have no agent options */
pub fn undo_agent_options(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE conversations DROP COLUMN agent_options;
         UPDATE environment SET schema_version = {};",
        V_AGENT_OPTIONS - 1
    ))
    .unwrap();
}
