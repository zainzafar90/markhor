/* v9; the last session total per agent session */
pub const USAGE_DDL: &str = "
CREATE TABLE usage_checkpoints (
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    native_session_id TEXT NOT NULL,
    usage TEXT NOT NULL,
    PRIMARY KEY (conversation_id, native_session_id)
);
";

/* old events: one run, main agent only; Codex input held cache */
pub const USAGE_JOURNAL: &str = "
DROP TRIGGER journal_no_update;

UPDATE journal SET envelope = json_set(envelope, '$.data', json_object(
    'scope', 'self_only',
    'completeness', 'children_unknown',
    'run', json_object(
        'uncached_input_tokens',
        CASE (SELECT c.harness FROM conversations c
              WHERE c.conversation_id = journal.conversation_id)
            WHEN 'codex' THEN max(0, json_extract(envelope, '$.data.input_tokens')
                - COALESCE(json_extract(envelope, '$.data.cache_read_tokens'), 0)
                - COALESCE(json_extract(envelope, '$.data.cache_write_tokens'), 0))
            ELSE json_extract(envelope, '$.data.input_tokens') END,
        'cache_read_tokens', json_extract(envelope, '$.data.cache_read_tokens'),
        'cache_write_tokens', json_extract(envelope, '$.data.cache_write_tokens'),
        'cache_write_5m_tokens', NULL,
        'cache_write_1h_tokens', NULL,
        'output_tokens', json_extract(envelope, '$.data.output_tokens'),
        'reported_cost_usd', NULL),
    'session', NULL,
    'models', json('[]')))
WHERE type = 'run.usage' AND json_type(envelope, '$.data.input_tokens') IS NOT NULL;

CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
";
