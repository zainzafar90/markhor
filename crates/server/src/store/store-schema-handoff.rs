/* v39; each agent keeps its own native session per chat */
pub const HANDOFF_DDL: &str = "
CREATE TABLE chat_sessions (
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    harness TEXT NOT NULL,
    acp_agent TEXT NOT NULL DEFAULT '',
    native_session_id TEXT NOT NULL CHECK (native_session_id <> ''),
    last_ordinal INTEGER NOT NULL DEFAULT 0 CHECK (last_ordinal >= 0),
    stale INTEGER NOT NULL DEFAULT 0 CHECK (stale IN (0, 1)),
    PRIMARY KEY (conversation_id, harness, acp_agent)
);

ALTER TABLE conversations ADD COLUMN pending_switch TEXT;
ALTER TABLE run_dispatches ADD COLUMN harness TEXT;
ALTER TABLE run_dispatches ADD COLUMN acp_agent TEXT;
ALTER TABLE rewinds ADD COLUMN prior_agent TEXT;
ALTER TABLE rewinds ADD COLUMN stale_keys TEXT;
";

/* a chat's current agent keeps the session it already has */
pub const HANDOFF_BACKFILL: &str = "
INSERT INTO chat_sessions (conversation_id, harness, acp_agent, native_session_id, last_ordinal)
SELECT conversation_id, harness, COALESCE(acp_agent, ''), resume_session_id, next_ordinal - 1
FROM conversations WHERE resume_session_id IS NOT NULL AND resume_session_id <> '';
";
