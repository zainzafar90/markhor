/* v40; same script for upgrade and fresh create */
pub const ACCOUNTS_DDL: &str = "
CREATE TABLE accounts (
    account_id TEXT PRIMARY KEY,
    harness TEXT NOT NULL CHECK (harness IN ('claude', 'codex', 'pi')),
    label TEXT NOT NULL CHECK (length(label) BETWEEN 1 AND 40),
    folder TEXT NOT NULL CHECK (folder <> ''),
    created_at TEXT NOT NULL,
    removed_at TEXT
);
CREATE UNIQUE INDEX accounts_label ON accounts (harness, label COLLATE NOCASE)
    WHERE removed_at IS NULL;

CREATE TABLE account_limits (
    account_id TEXT PRIMARY KEY REFERENCES accounts (account_id),
    limits TEXT NOT NULL
);

ALTER TABLE conversations ADD COLUMN account_id TEXT;
ALTER TABLE run_dispatches ADD COLUMN account_id TEXT;

CREATE TABLE chat_sessions_with_account (
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    harness TEXT NOT NULL,
    acp_agent TEXT NOT NULL DEFAULT '',
    account_id TEXT NOT NULL DEFAULT '',
    native_session_id TEXT NOT NULL CHECK (native_session_id <> ''),
    last_ordinal INTEGER NOT NULL DEFAULT 0 CHECK (last_ordinal >= 0),
    stale INTEGER NOT NULL DEFAULT 0 CHECK (stale IN (0, 1)),
    PRIMARY KEY (conversation_id, harness, acp_agent, account_id)
);
INSERT INTO chat_sessions_with_account
    (conversation_id, harness, acp_agent, native_session_id, last_ordinal, stale)
SELECT conversation_id, harness, acp_agent, native_session_id, last_ordinal, stale
FROM chat_sessions;
DROP TABLE chat_sessions;
ALTER TABLE chat_sessions_with_account RENAME TO chat_sessions;
";
