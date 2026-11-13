use markhor_server::V_CLONE_URL;
use rusqlite::Connection;

/* the version before: projects keep no clone url */
pub fn undo_clone_url(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE projects DROP COLUMN clone_url;
         UPDATE environment SET schema_version = {};",
        V_CLONE_URL - 1
    ))
    .unwrap();
}
