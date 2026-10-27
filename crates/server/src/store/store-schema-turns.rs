/* v19; the timeline reads turns without scanning text */
pub const TURNS_DDL: &str = "
CREATE INDEX blocks_user_turns ON blocks (conversation_id, ordinal) WHERE kind = 'user_text';
";

/* v44; rewind_id exists only after v28, so this runs later */
pub const TURNS_COVERING_DDL: &str = "
DROP INDEX IF EXISTS blocks_user_turns;
CREATE INDEX blocks_user_turns
ON blocks (conversation_id, ordinal, block_id, rewind_id) WHERE kind = 'user_text';
";
