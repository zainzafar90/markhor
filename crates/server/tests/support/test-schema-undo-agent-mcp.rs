use rusqlite::Connection;

/* v36: no agent tool setting or creation rows */
pub fn undo_v37(conn: &Connection) {
    conn.execute_batch(
        "DROP TABLE agent_creations;
         DROP TABLE project_agent_tools;
         UPDATE environment SET schema_version = 36;",
    )
    .unwrap();
}
