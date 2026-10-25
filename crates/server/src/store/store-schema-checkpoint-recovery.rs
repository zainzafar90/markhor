pub const CHECKPOINT_RECOVERY_DDL: &str = "
CREATE TABLE checkpoint_restore_operations (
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
INSERT INTO checkpoint_restore_operations SELECT restore_id, conversation_id, target_run_id,
    safety_tree, root_cwd, state, after_checkpoint, started_at, finished_at, safety_modes FROM checkpoint_restores;
CREATE TABLE checkpoint_restore_entries (
    restore_id TEXT NOT NULL REFERENCES checkpoint_restore_operations (restore_id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    PRIMARY KEY (restore_id, path)
) WITHOUT ROWID;
INSERT INTO checkpoint_restore_entries SELECT * FROM checkpoint_restore_paths;
DROP TABLE checkpoint_restore_paths;
DROP TABLE checkpoint_restores;
ALTER TABLE checkpoint_restore_operations RENAME TO checkpoint_restores;
ALTER TABLE checkpoint_restore_entries RENAME TO checkpoint_restore_paths;
CREATE INDEX checkpoint_restores_open ON checkpoint_restores (state)
WHERE state IN ('started', 'undoing');
";
