/* v19; the timeline reads turns without scanning text */
pub const TURNS_DDL: &str = "
CREATE INDEX blocks_user_turns ON blocks (conversation_id, ordinal) WHERE kind = 'user_text';
";
