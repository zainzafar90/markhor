/* v34; times are unix seconds, next_due_at is the durable timer */
pub const SCHEDULE_DDL: &str = "
CREATE TABLE schedule_tasks (
    task_id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 80),
    prompt TEXT NOT NULL CHECK (length(prompt) BETWEEN 1 AND 20000),
    schedule TEXT NOT NULL CHECK (json_valid(schedule)),
    time_zone TEXT NOT NULL,
    target TEXT NOT NULL CHECK (json_valid(target)),
    target_conversation_id TEXT,
    enabled INTEGER NOT NULL DEFAULT 0 CHECK (enabled IN (0, 1)),
    created_by TEXT NOT NULL CHECK (created_by IN ('person', 'agent')),
    version INTEGER NOT NULL DEFAULT 1,
    anchor_at INTEGER NOT NULL,
    next_due_at INTEGER,
    paused_reason TEXT,
    catch_up_minutes INTEGER NOT NULL CHECK (catch_up_minutes BETWEEN 0 AND 1440),
    limit_guard_percent INTEGER NOT NULL CHECK (limit_guard_percent BETWEEN 1 AND 100),
    moved_on_seq INTEGER,
    notice_day INTEGER,
    created_at TEXT NOT NULL,
    CHECK (enabled = 0 OR next_due_at IS NOT NULL)
);
CREATE INDEX schedule_due ON schedule_tasks (next_due_at) WHERE enabled = 1;
CREATE INDEX schedule_by_chat ON schedule_tasks (target_conversation_id)
WHERE target_conversation_id IS NOT NULL;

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
    UNIQUE (task_id, due_at),
    CHECK ((state IN ('done', 'failed', 'skipped', 'missed')) = (ended_at IS NOT NULL))
);
CREATE INDEX schedule_open_runs ON schedule_runs (state)
WHERE state IN ('pending', 'queued', 'running');
";
