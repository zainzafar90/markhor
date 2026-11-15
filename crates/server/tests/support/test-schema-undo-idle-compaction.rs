use markhor_server::V_IDLE_COMPACTION;
use rusqlite::Connection;

pub fn undo_idle_compaction(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE server_settings DROP COLUMN idle_compaction;
         ALTER TABLE receipts DROP COLUMN skip_idle_compaction;
         UPDATE environment SET schema_version = {};",
        V_IDLE_COMPACTION - 1
    ))
    .unwrap();
}
