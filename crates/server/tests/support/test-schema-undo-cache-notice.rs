use markhor_server::V_CACHE_NOTICE;
use rusqlite::Connection;

pub fn undo_cache_notice(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE conversations DROP COLUMN last_model_at;
         ALTER TABLE conversations DROP COLUMN context_tokens;
         UPDATE environment SET schema_version = {};",
        V_CACHE_NOTICE - 1
    ))
    .unwrap();
}
