pub const V_RUN_RETRIES: i64 = 55;

/* v54; safe twice; sent_text fills once */
pub const RUN_RETRIES_DDL: &str = "
CREATE TABLE IF NOT EXISTS run_retries (
    run_id TEXT PRIMARY KEY REFERENCES run_dispatches (run_id),
    recovery_session_id TEXT NOT NULL,
    resume INTEGER NOT NULL CHECK (resume IN (0, 1)),
    sent_text TEXT
);
CREATE TRIGGER IF NOT EXISTS run_retries_fill_once BEFORE UPDATE ON run_retries
WHEN OLD.sent_text IS NOT NULL OR NEW.sent_text IS NULL
    OR NEW.run_id <> OLD.run_id OR NEW.recovery_session_id <> OLD.recovery_session_id
    OR NEW.resume <> OLD.resume
BEGIN SELECT RAISE(ABORT, 'run retries are immutable'); END;
CREATE TRIGGER IF NOT EXISTS run_retries_no_delete BEFORE DELETE ON run_retries
BEGIN SELECT RAISE(ABORT, 'run retries are immutable'); END;
";
