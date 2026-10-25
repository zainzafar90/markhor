/* v16; not journaled, so a rebuild keeps them */
pub const SCRIPTS_DDL: &str = "
CREATE TABLE project_scripts (
    project_id TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    name TEXT NOT NULL CHECK (name <> ''),
    command TEXT NOT NULL CHECK (command <> ''),
    timeout_secs INTEGER NOT NULL CHECK (timeout_secs > 0),
    PRIMARY KEY (project_id, name)
);

CREATE TABLE script_runs (
    run_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    name TEXT NOT NULL,
    command TEXT NOT NULL,
    trigger TEXT NOT NULL CHECK (trigger IN ('setup', 'manual')),
    status TEXT NOT NULL CHECK (status IN ('running', 'succeeded', 'failed', 'timed_out',
        'stopped', 'unknown')),
    exit_code INTEGER,
    output TEXT NOT NULL DEFAULT '',
    output_truncated INTEGER NOT NULL DEFAULT 0 CHECK (output_truncated IN (0, 1)),
    process_group INTEGER CHECK (process_group > 1),
    start_marker TEXT,
    started_at TEXT NOT NULL,
    ended_at TEXT
);
CREATE UNIQUE INDEX script_runs_one_running ON script_runs (conversation_id, name)
WHERE status = 'running';
CREATE INDEX script_runs_by_conversation ON script_runs (conversation_id, name, started_at);

CREATE TABLE model_favourites (
    harness TEXT NOT NULL CHECK (harness IN ('claude', 'codex', 'opencode', 'pi', 'fake')),
    model TEXT NOT NULL CHECK (model <> ''),
    added_at TEXT NOT NULL,
    PRIMARY KEY (harness, model)
);
";
