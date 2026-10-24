/* v9; NOT NULL so a turn never guesses */
pub const SETTINGS_DDL: &str = "
ALTER TABLE conversations ADD COLUMN subagents TEXT NOT NULL DEFAULT 'on'
    CHECK (subagents IN ('on', 'off'));
";

/* older chats keep today's behaviour and cache */
pub const SETTINGS_JOURNAL: &str = "
DROP TRIGGER journal_no_update;

UPDATE journal SET envelope = json_set(envelope, '$.data.subagents', 'on')
WHERE type = 'conversation.created' AND json_type(envelope, '$.data.subagents') IS NULL;

CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
";
