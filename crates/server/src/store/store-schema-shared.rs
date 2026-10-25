/* v25; a promoted steer names its run */
pub const STEER_RUN_DDL: &str = "
ALTER TABLE command_states ADD COLUMN steer_run_id TEXT;
";

/* v25; a server shared by turns, stopped at boot */
pub const SHARED_PROCESSES_DDL: &str = "
CREATE TABLE shared_processes (
    harness TEXT PRIMARY KEY,
    process_group INTEGER NOT NULL CHECK (process_group > 1),
    start_marker TEXT NOT NULL CHECK (start_marker <> '')
);
";
