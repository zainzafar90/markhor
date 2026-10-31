use rusqlite::Connection;

/* v39: no accounts; sessions keyed by agent only */
pub fn undo_v40(conn: &Connection) {
    crate::support::schema_undo_transfer::undo_v41(conn);

    conn.execute_batch(
        "DROP TABLE account_limits;
         DROP INDEX accounts_label;
         DROP TABLE accounts;
         ALTER TABLE conversations DROP COLUMN account_id;
         ALTER TABLE run_dispatches DROP COLUMN account_id;
         CREATE TABLE chat_sessions_old (
             conversation_id TEXT NOT NULL
                 REFERENCES conversations (conversation_id) ON DELETE CASCADE,
             harness TEXT NOT NULL,
             acp_agent TEXT NOT NULL DEFAULT '',
             native_session_id TEXT NOT NULL CHECK (native_session_id <> ''),
             last_ordinal INTEGER NOT NULL DEFAULT 0 CHECK (last_ordinal >= 0),
             stale INTEGER NOT NULL DEFAULT 0 CHECK (stale IN (0, 1)),
             PRIMARY KEY (conversation_id, harness, acp_agent)
         );
         INSERT INTO chat_sessions_old
             SELECT conversation_id, harness, acp_agent, native_session_id, last_ordinal, stale
             FROM chat_sessions WHERE account_id = '';
         DROP TABLE chat_sessions;
         ALTER TABLE chat_sessions_old RENAME TO chat_sessions;
         UPDATE environment SET schema_version = 39;",
    )
    .unwrap();
}
