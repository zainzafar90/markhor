use markhor_server::V_AGENT_LIMITS;
use rusqlite::Connection;

/* the version before: two limits tables */
pub fn undo_agent_limits(conn: &Connection) {
    conn.execute_batch(&format!(
        "CREATE TABLE usage_limits (
             harness TEXT PRIMARY KEY CHECK (harness IN ('claude', 'codex', 'opencode', 'fake')),
             limits TEXT NOT NULL
         );
         CREATE TABLE account_limits (
             account_id TEXT PRIMARY KEY REFERENCES accounts (account_id),
             limits TEXT NOT NULL
         );
         INSERT INTO usage_limits SELECT harness, limits FROM agent_limits WHERE account_id = '';
         INSERT INTO account_limits SELECT account_id, limits FROM agent_limits WHERE account_id <> '';
         DROP TABLE agent_limits;
         UPDATE environment SET schema_version = {};",
        V_AGENT_LIMITS - 1
    ))
    .unwrap();
}
