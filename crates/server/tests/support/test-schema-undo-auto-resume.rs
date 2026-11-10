use markhor_server::V_AUTO_RESUME;
use rusqlite::Connection;

/* the version before: chats have no auto-resume flag */
pub fn undo_auto_resume(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE conversations DROP COLUMN auto_resume;
         UPDATE environment SET schema_version = {};",
        V_AUTO_RESUME - 1
    ))
    .unwrap();
}
