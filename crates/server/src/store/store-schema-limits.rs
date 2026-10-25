/* v10; latest merged limits per agent */
pub const LIMITS_DDL: &str = "
CREATE TABLE usage_limits (
    harness TEXT PRIMARY KEY CHECK (harness IN ('claude', 'codex', 'opencode', 'fake')),
    limits TEXT NOT NULL
);
CREATE INDEX journal_by_type ON journal (type, run_id);
";

/* default_model never changed before v10 */
pub const MODEL_SETTING_JOURNAL: &str = "
DROP TRIGGER journal_no_update;

UPDATE journal SET envelope = json_set(envelope, '$.data.default_model',
    (SELECT c.default_model FROM conversations c
     WHERE c.conversation_id = journal.conversation_id))
WHERE type = 'conversation.settings_changed'
    AND json_type(envelope, '$.data.default_model') IS NULL;

CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
";
