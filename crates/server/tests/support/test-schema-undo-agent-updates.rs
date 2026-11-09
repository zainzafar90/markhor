use markhor_server::V_AGENT_UPDATES;
use rusqlite::Connection;

/* v53: no saved agent updates */
pub fn undo_v54(conn: &Connection) {
    crate::support::schema_undo_create_fetch::undo_v55(conn);

    conn.execute_batch(&format!(
        "DROP TABLE agent_updates;
         UPDATE environment SET schema_version = {};",
        V_AGENT_UPDATES - 1
    ))
    .unwrap();
}
