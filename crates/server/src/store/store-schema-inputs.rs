/* v20; reconcile matches what the agent was sent */
pub const INPUTS_DDL: &str = "
CREATE TABLE run_inputs (
    run_id TEXT PRIMARY KEY REFERENCES run_dispatches (run_id),
    sent_text TEXT NOT NULL
);
CREATE TRIGGER run_inputs_no_update BEFORE UPDATE ON run_inputs
BEGIN SELECT RAISE(ABORT, 'run inputs are immutable'); END;
CREATE TRIGGER run_inputs_no_delete BEFORE DELETE ON run_inputs
BEGIN SELECT RAISE(ABORT, 'run inputs are immutable'); END;

ALTER TABLE blocks ADD COLUMN end_reason TEXT CHECK (end_reason IN ('rate_limit', 'usage_limit',
    'overloaded', 'signed_out', 'context_full', 'aborted'));
";
