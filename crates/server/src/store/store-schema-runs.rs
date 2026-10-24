/* v4; dispatch facts are kept, owned processes cleared */
pub const RUNS_DDL: &str = "
CREATE TABLE run_dispatches (
    run_id TEXT PRIMARY KEY,
    command_id TEXT NOT NULL UNIQUE REFERENCES receipts (command_id),
    native_session_id TEXT NOT NULL,
    resume INTEGER NOT NULL CHECK (resume IN (0, 1)),
    dispatched_at TEXT NOT NULL
);
CREATE TRIGGER run_dispatches_no_update BEFORE UPDATE ON run_dispatches
BEGIN SELECT RAISE(ABORT, 'run dispatches are immutable'); END;
CREATE TRIGGER run_dispatches_no_delete BEFORE DELETE ON run_dispatches
BEGIN SELECT RAISE(ABORT, 'run dispatches are immutable'); END;

CREATE TABLE run_processes (
    run_id TEXT PRIMARY KEY REFERENCES run_dispatches (run_id),
    process_group INTEGER NOT NULL CHECK (process_group > 1),
    start_marker TEXT NOT NULL CHECK (start_marker <> '')
);
";

/* v5; backfilled from journaled reconciles */
pub const RECOVERY_DDL: &str = "
ALTER TABLE blocks ADD COLUMN recovery_outcome TEXT
    CHECK (recovery_outcome IN ('not_started', 'completed', 'interrupted', 'unknown'));
ALTER TABLE blocks ADD COLUMN recovery_evidence TEXT;

UPDATE blocks SET (recovery_outcome, recovery_evidence) = (
    SELECT json_extract(j.envelope, '$.data.outcome'), json_extract(j.envelope, '$.data.evidence')
    FROM journal j WHERE j.command_id = blocks.command_id AND j.type = 'run.reconciled'
    ORDER BY j.seq DESC LIMIT 1)
WHERE kind = 'user_text';
";
