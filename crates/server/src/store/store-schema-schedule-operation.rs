/* v42; a Run now click is its own run: it never takes a timer's second */
pub const SCHEDULE_OPERATION_DDL: &str = "
ALTER TABLE schedule_runs RENAME TO schedule_runs_before_v42;
CREATE TABLE schedule_runs (
    run_id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES schedule_tasks (task_id),
    due_at INTEGER NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('pending', 'queued', 'running', 'done', 'failed',
        'skipped', 'missed')),
    reason TEXT,
    conversation_id TEXT,
    command_id TEXT UNIQUE,
    created_at INTEGER NOT NULL,
    ended_at INTEGER,
    operation_id TEXT,
    CHECK ((state IN ('done', 'failed', 'skipped', 'missed')) = (ended_at IS NOT NULL))
);
INSERT INTO schedule_runs (run_id, task_id, due_at, state, reason, conversation_id, command_id,
    created_at, ended_at)
SELECT run_id, task_id, due_at, state, reason, conversation_id, command_id, created_at, ended_at
FROM schedule_runs_before_v42;
DROP TABLE schedule_runs_before_v42;
CREATE UNIQUE INDEX schedule_runs_by_slot ON schedule_runs (task_id, due_at)
WHERE operation_id IS NULL;
CREATE UNIQUE INDEX schedule_runs_by_operation ON schedule_runs (task_id, operation_id)
WHERE operation_id IS NOT NULL;
CREATE INDEX schedule_open_runs ON schedule_runs (state)
WHERE state IN ('pending', 'queued', 'running');
";
