/* v21; one chat per agent session, and agent to-do lists */
pub const IMPORT_DDL: &str = "
CREATE TABLE imported_sessions (
    conversation_id TEXT PRIMARY KEY REFERENCES conversations (conversation_id),
    harness TEXT NOT NULL,
    native_session_id TEXT NOT NULL,
    source_path TEXT NOT NULL,
    total INTEGER NOT NULL,
    shown INTEGER NOT NULL,
    imported_at TEXT NOT NULL,
    UNIQUE (harness, native_session_id)
);

CREATE TABLE todo_lists (
    conversation_id TEXT PRIMARY KEY REFERENCES conversations (conversation_id),
    items TEXT NOT NULL,
    seq INTEGER NOT NULL
);
";
