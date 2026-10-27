/* v43; an unknown steer's session is retired, and its lookup is indexed */
pub const FENCE_DDL: &str = "
ALTER TABLE conversations ADD COLUMN retire_session INTEGER NOT NULL DEFAULT 0;

CREATE INDEX command_states_unknown ON command_states (conversation_id)
WHERE status = 'dispatch_unknown';
";
