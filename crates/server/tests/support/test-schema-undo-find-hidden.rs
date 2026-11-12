use markhor_server::V_FIND_HIDDEN;
use rusqlite::Connection;

/* the version before: find reads whole replies */
pub fn undo_find_hidden(conn: &Connection) {
    conn.execute_batch(&format!(
        "DROP TRIGGER block_hidden_insert;
         DROP TRIGGER block_hidden_text;
         DROP TRIGGER block_hidden_kind;
         DROP TRIGGER block_hidden_delete;
         DROP TABLE block_hidden;
         DROP TABLE IF EXISTS block_hidden_fill;
         UPDATE environment SET schema_version = {};",
        V_FIND_HIDDEN - 1
    ))
    .unwrap();
}
