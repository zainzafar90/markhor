use markhor_server::V_BACKGROUND_TASKS;
use rusqlite::Connection;

/* the version before: no background task switches */
pub fn undo_background_tasks(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE server_settings DROP COLUMN show_background_claude;
         ALTER TABLE server_settings DROP COLUMN show_background_codex;
         ALTER TABLE server_settings DROP COLUMN show_background_opencode;
         UPDATE environment SET schema_version = {};",
        V_BACKGROUND_TASKS - 1
    ))
    .unwrap();
}
