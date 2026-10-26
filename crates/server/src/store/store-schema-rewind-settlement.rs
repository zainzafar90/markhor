/* no backfill: a fork's source session misreconciles */
pub const REWIND_SETTLEMENT_DDL: &str = "
ALTER TABLE run_dispatches ADD COLUMN recovery_session_id TEXT;
ALTER TABLE checkpoint_restores ADD COLUMN rewind TEXT
    CHECK (rewind IS NULL OR json_valid(rewind));
UPDATE checkpoint_restores AS r SET rewind = (
    SELECT json_object('expected', 0, 'rewound', json_extract(j.envelope, '$.data'))
    FROM journal j WHERE j.type = 'conversation.rewound' AND j.conversation_id = r.conversation_id
      AND json_extract(j.envelope, '$.data.rewind_id') = r.restore_id LIMIT 1)
WHERE r.restore_id IN (SELECT restore_id FROM rewinds);
";
