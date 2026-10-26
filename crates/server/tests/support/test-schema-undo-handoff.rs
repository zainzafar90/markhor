use rusqlite::Connection;

/* v38: no per-agent sessions, pending switch or agent facts */
pub fn undo_v39(conn: &Connection) {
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
