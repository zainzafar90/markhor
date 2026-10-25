/* v13; each agent starts in its native mode */
pub const CONTROLS_DDL: &str = "
ALTER TABLE conversations ADD COLUMN permission_mode TEXT NOT NULL DEFAULT 'ask'
    CHECK (permission_mode IN ('ask', 'auto_accept_edits', 'auto', 'full_access'));
ALTER TABLE conversations ADD COLUMN plan TEXT NOT NULL DEFAULT 'off'
    CHECK (plan IN ('on', 'off'));
ALTER TABLE conversations ADD COLUMN effort TEXT NOT NULL DEFAULT 'default';
ALTER TABLE command_states ADD COLUMN edited_text TEXT;
";

pub const NATIVE_MODE: &str = "CASE harness
    WHEN 'codex' THEN 'auto_accept_edits'
    WHEN 'opencode' THEN 'full_access'
    WHEN 'pi' THEN 'full_access'
    ELSE 'ask' END";

/* older settings events gain the stored defaults */
pub fn controls_backfill() -> String {
    format!(
        "UPDATE conversations SET permission_mode = {NATIVE_MODE};

        DROP TRIGGER journal_no_update;

        UPDATE journal SET envelope = json_set(envelope,
            '$.data.permission_mode', (SELECT c.permission_mode FROM conversations c
                WHERE c.conversation_id = journal.conversation_id),
            '$.data.plan', 'off',
            '$.data.effort', 'default')
        WHERE type = 'conversation.settings_changed'
            AND json_type(envelope, '$.data.permission_mode') IS NULL;

        CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
        BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;"
    )
}
