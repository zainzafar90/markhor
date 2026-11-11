use markhor_server::V_CHAT_ORDER;
use rusqlite::Connection;

/* the version before: chats have no custom order */
pub fn undo_chat_order(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE conversations DROP COLUMN sort_order;
         UPDATE environment SET schema_version = {};",
        V_CHAT_ORDER - 1
    ))
    .unwrap();
}
