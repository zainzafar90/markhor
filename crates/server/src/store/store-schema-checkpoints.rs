/* v25; trees live in the private store, rows stay small */
pub const CHECKPOINTS_DDL: &str = "
CREATE TABLE checkpoints (
    checkpoint_id INTEGER PRIMARY KEY AUTOINCREMENT,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    run_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('start', 'end')),
    status TEXT NOT NULL CHECK (status IN ('ready', 'partial', 'missing', 'error', 'dropped')),
    reason TEXT CHECK (reason IN ('not_git', 'no_project', 'timed_out', 'too_big', 'failed')),
    tree_id TEXT,
    head TEXT,
    scope_cwd TEXT,
    skipped INTEGER NOT NULL DEFAULT 0 CHECK (skipped >= 0),
    files INTEGER NOT NULL DEFAULT 0 CHECK (files >= 0),
    added INTEGER NOT NULL DEFAULT 0 CHECK (added >= 0),
    deleted INTEGER NOT NULL DEFAULT 0 CHECK (deleted >= 0),
    standin INTEGER NOT NULL DEFAULT 0 CHECK (standin IN (0, 1)),
    captured_at TEXT NOT NULL,
    UNIQUE (run_id, kind)
);
CREATE INDEX checkpoints_by_chat ON checkpoints (conversation_id, checkpoint_id);

CREATE TABLE checkpoint_files (
    run_id TEXT NOT NULL,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    path TEXT NOT NULL CHECK (path <> ''),
    kind TEXT NOT NULL CHECK (kind IN ('added', 'modified', 'deleted', 'renamed')),
    from_path TEXT,
    added INTEGER NOT NULL DEFAULT 0 CHECK (added >= 0),
    deleted INTEGER NOT NULL DEFAULT 0 CHECK (deleted >= 0),
    PRIMARY KEY (run_id, path)
) WITHOUT ROWID;

CREATE TABLE checkpoint_skips (
    run_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('start', 'end')),
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    why TEXT NOT NULL CHECK (why IN ('too_big', 'over_budget', 'nested_repo', 'bad_name')),
    PRIMARY KEY (run_id, kind, path)
) WITHOUT ROWID;

CREATE TABLE checkpoint_restores (
    restore_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    target_run_id TEXT NOT NULL,
    safety_tree TEXT NOT NULL,
    root_cwd TEXT,
    state TEXT NOT NULL CHECK (state IN ('started', 'undoing', 'done', 'undone', 'recovered')),
    after_checkpoint INTEGER NOT NULL,
    started_at TEXT NOT NULL,
    finished_at TEXT,
    safety_modes TEXT NOT NULL DEFAULT '{}'
        CHECK (json_valid(safety_modes) AND json_type(safety_modes) = 'object')
);
CREATE INDEX checkpoint_restores_open ON checkpoint_restores (state)
WHERE state IN ('started', 'undoing');

CREATE TABLE checkpoint_restore_paths (
    restore_id TEXT NOT NULL REFERENCES checkpoint_restores (restore_id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    PRIMARY KEY (restore_id, path)
) WITHOUT ROWID;
";
