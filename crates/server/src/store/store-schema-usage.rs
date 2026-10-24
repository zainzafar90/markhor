/* v9; old Codex input counted cached tokens */
pub const USAGE_JOURNAL: &str = "
DROP TRIGGER journal_no_update;

UPDATE journal SET envelope = json_set(json_remove(envelope, '$.data.input_tokens'),
    '$.data.uncached_input_tokens',
    CASE (SELECT c.harness FROM conversations c WHERE c.conversation_id = journal.conversation_id)
        WHEN 'codex' THEN max(0, json_extract(envelope, '$.data.input_tokens')
            - COALESCE(json_extract(envelope, '$.data.cache_read_tokens'), 0)
            - COALESCE(json_extract(envelope, '$.data.cache_write_tokens'), 0))
        ELSE json_extract(envelope, '$.data.input_tokens') END,
    '$.data.cache_write_5m_tokens', NULL,
    '$.data.cache_write_1h_tokens', NULL,
    '$.data.reported_cost_usd', NULL)
WHERE type = 'run.usage' AND json_type(envelope, '$.data.input_tokens') IS NOT NULL;

CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
";
