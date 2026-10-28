/* v45; key/value so a new setting needs no migration */
pub const WORKTREE_SETTINGS_DDL: &str = "
CREATE TABLE worktree_settings (
    key TEXT PRIMARY KEY CHECK (key <> ''),
    value TEXT NOT NULL
) WITHOUT ROWID;

CREATE TABLE worktree_setup_steps (
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    stage TEXT NOT NULL CHECK (stage IN ('copy_files', 'script')),
    status TEXT NOT NULL CHECK (status IN
        ('pending', 'running', 'succeeded', 'failed', 'skipped', 'cancelled')),
    detail TEXT,
    PRIMARY KEY (conversation_id, stage)
) WITHOUT ROWID;
";
