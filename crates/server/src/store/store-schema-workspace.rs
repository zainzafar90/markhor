use rusqlite::Connection;

use crate::op_error::OpError;

/* v8; projects are soft-removed, folders never touched */
pub const WORKSPACE_DDL: &str = "
CREATE TABLE projects (
    project_id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK (name <> ''),
    path TEXT NOT NULL CHECK (path <> ''),
    default_harness TEXT NOT NULL
        CHECK (default_harness IN ('claude', 'codex', 'opencode', 'pi', 'acp', 'cursor', 'fake')),
    created_at TEXT NOT NULL,
    last_active_at TEXT NOT NULL,
    removed_at TEXT
);
CREATE UNIQUE INDEX projects_live_path ON projects (path) WHERE removed_at IS NULL;
CREATE INDEX projects_by_activity ON projects (last_active_at DESC, project_id DESC)
WHERE removed_at IS NULL;

CREATE TABLE project_references (
    project_id TEXT NOT NULL REFERENCES projects (project_id),
    position INTEGER NOT NULL CHECK (position >= 0),
    path TEXT NOT NULL CHECK (path <> ''),
    hint TEXT,
    PRIMARY KEY (project_id, position),
    UNIQUE (project_id, path)
);

CREATE TABLE worktrees (
    worktree_id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (project_id),
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    kind TEXT NOT NULL CHECK (kind IN ('folder', 'branch')),
    path TEXT NOT NULL CHECK (path <> ''),
    branch TEXT NOT NULL CHECK (branch <> ''),
    base_branch TEXT NOT NULL CHECK (base_branch <> ''),
    base_commit TEXT NOT NULL CHECK (base_commit <> ''),
    state TEXT NOT NULL CHECK (state IN ('active', 'merged', 'abandoned', 'removed')),
    pr_url TEXT,
    pr_number INTEGER CHECK (pr_number > 0),
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX worktrees_live_conversation ON worktrees (conversation_id)
WHERE state <> 'removed';
CREATE UNIQUE INDEX worktrees_live_folder ON worktrees (path)
WHERE state <> 'removed' AND kind = 'folder';
CREATE INDEX worktrees_by_project ON worktrees (project_id, state);
CREATE INDEX worktrees_live ON worktrees (state) WHERE state <> 'removed';

ALTER TABLE conversations ADD COLUMN project_id TEXT REFERENCES projects (project_id);
ALTER TABLE conversations ADD COLUMN worktree_id TEXT REFERENCES worktrees (worktree_id);
ALTER TABLE conversations ADD COLUMN archived_at TEXT;
CREATE INDEX conversations_by_project ON conversations (project_id)
WHERE project_id IS NOT NULL;
";

const PATCH_JOURNAL: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, 'conversation_id TEXT NOT NULL,', 'conversation_id TEXT,')
WHERE type = 'table' AND name = 'journal';
";

/* sqlite's documented NOT NULL removal; no table rebuild */
pub fn allow_projectless_journal(conn: &Connection) -> Result<(), OpError> {
    let version: i64 = conn.query_row("PRAGMA schema_version", [], |row| row.get(0))?;

    conn.execute_batch("PRAGMA writable_schema = ON")?;

    let patched = conn
        .execute_batch(PATCH_JOURNAL)
        .and_then(|()| conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 1)));

    conn.execute_batch("PRAGMA writable_schema = OFF")?;
    patched?;

    let not_null: bool = conn.query_row(
        "SELECT \"notnull\" FROM pragma_table_info('journal') WHERE name = 'conversation_id'",
        [],
        |row| row.get(0),
    )?;

    if not_null {
        return Err(OpError::Persistence(
            "journal.conversation_id is still NOT NULL after the v8 patch".to_owned(),
        ));
    }

    Ok(())
}
