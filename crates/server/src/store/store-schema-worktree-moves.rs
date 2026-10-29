pub const WORKTREE_MOVES_DDL: &str = "
CREATE TABLE pending_worktree_moves (
    conversation_id TEXT PRIMARY KEY,
    worktree_id TEXT NOT NULL UNIQUE,
    previous_cwd TEXT NOT NULL CHECK (previous_cwd <> ''),
    cwd TEXT NOT NULL CHECK (cwd <> ''),
    transferred INTEGER NOT NULL DEFAULT 0 CHECK (transferred IN (0, 1))
) WITHOUT ROWID;
";
