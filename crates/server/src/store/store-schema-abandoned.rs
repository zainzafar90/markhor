/* v48; abandoned ids stay refused */
pub const ABANDONED_DDL: &str = "
CREATE TABLE abandoned_commands (
    command_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    abandoned_at TEXT NOT NULL
) WITHOUT ROWID;
";
