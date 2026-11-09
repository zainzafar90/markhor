pub const V_SESSION_OWNERS: i64 = 61;

/* safe twice; first claimer wins on old duplicates */
pub const SESSION_OWNERS_DDL: &str = "
CREATE TABLE IF NOT EXISTS native_session_owners (
    harness TEXT NOT NULL,
    native_session_id TEXT NOT NULL,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    PRIMARY KEY (harness, native_session_id)
);
INSERT OR IGNORE INTO native_session_owners (harness, native_session_id, conversation_id)
SELECT harness, native_session_id, conversation_id FROM imported_sessions;
INSERT OR IGNORE INTO native_session_owners (harness, native_session_id, conversation_id)
SELECT harness, resume_session_id, conversation_id FROM conversations
WHERE harness IS NOT NULL AND resume_session_id IS NOT NULL
ORDER BY conversation_id;
INSERT OR IGNORE INTO native_session_owners (harness, native_session_id, conversation_id)
SELECT harness, native_session_id, conversation_id FROM chat_sessions
ORDER BY conversation_id;
";
