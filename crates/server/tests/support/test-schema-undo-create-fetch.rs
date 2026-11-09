use markhor_server::V_CREATE_FETCH;
use rusqlite::Connection;

/* v55: chats keep no base fetch outcome */
pub fn undo_v56(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE conversations DROP COLUMN base_fetch;
         UPDATE environment SET schema_version = {};",
        V_CREATE_FETCH - 1
    ))
    .unwrap();
}
