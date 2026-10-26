use rusqlite::Connection;

pub fn undo_v39(conn: &Connection) {
    crate::support::schema_undo_accounts::undo_v40(conn);
    conn.execute_batch(
        "DROP TABLE chat_sessions;
         ALTER TABLE conversations DROP COLUMN pending_switch;
         ALTER TABLE run_dispatches DROP COLUMN harness;
         ALTER TABLE run_dispatches DROP COLUMN acp_agent;
         ALTER TABLE rewinds DROP COLUMN prior_agent;
         ALTER TABLE rewinds DROP COLUMN stale_keys;
         UPDATE environment SET schema_version = 38;",
    )
    .unwrap();
}
