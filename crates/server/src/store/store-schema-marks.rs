/* v13; seen, pin and snooze, shared by all devices */
pub const MARKS_DDL: &str = "
ALTER TABLE conversations ADD COLUMN seen_seq INTEGER NOT NULL DEFAULT 0 CHECK (seen_seq >= 0);
ALTER TABLE conversations ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1));
ALTER TABLE conversations ADD COLUMN snooze_after_seq INTEGER;
ALTER TABLE conversations ADD COLUMN snooze_until TEXT;

CREATE INDEX journal_output_by_conversation ON journal (conversation_id, seq)
    WHERE type IN ('run.ended', 'run.approval_requested', 'run.question_asked',
        'run.dispatch_unknown');
";

/* chats from before v13 start out seen */
pub const MARKS_BACKFILL: &str = "
UPDATE conversations SET seen_seq = (SELECT COALESCE(MAX(seq), 0) FROM journal);
";

/* the last finished or needs-you output; must match the index */
pub const OUTPUT_SEQ: &str = "(SELECT COALESCE(MAX(j.seq), 0) FROM journal j
    WHERE j.conversation_id = c.conversation_id
    AND j.type IN ('run.ended', 'run.approval_requested', 'run.question_asked',
        'run.dispatch_unknown'))";
