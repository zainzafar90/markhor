/* v47; the last run end is one index seek per chat */
pub const RUN_ENDS_DDL: &str = "
CREATE INDEX blocks_run_ends ON blocks (conversation_id, ordinal)
WHERE kind = 'run_status' AND rewind_id IS NULL;
";
