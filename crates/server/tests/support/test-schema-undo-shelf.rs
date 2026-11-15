use markhor_server::V_SHELF;
use rusqlite::Connection;

pub fn undo_shelf(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE server_settings DROP COLUMN shelf_after;
         ALTER TABLE server_settings DROP COLUMN shelf_keep_open_prs;
         ALTER TABLE conversations DROP COLUMN keep_on_deck;
         UPDATE environment SET schema_version = {};",
        V_SHELF - 1
    ))
    .unwrap();
}
