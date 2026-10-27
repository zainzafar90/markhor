/* v42; a Run now retry finds its run */
pub const SCHEDULE_OPERATION_DDL: &str = "
ALTER TABLE schedule_runs ADD COLUMN operation_id TEXT;
CREATE UNIQUE INDEX schedule_runs_by_operation ON schedule_runs (task_id, operation_id)
WHERE operation_id IS NOT NULL;
";
