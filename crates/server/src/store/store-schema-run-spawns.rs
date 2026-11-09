pub const V_RUN_SPAWNS: i64 = 58;

/* v58; safe twice; running runs may hold an agent */
pub const RUN_SPAWNS_DDL: &str = "
CREATE TABLE IF NOT EXISTS run_spawns (
    run_id TEXT PRIMARY KEY REFERENCES run_dispatches (run_id),
    attempted_at TEXT NOT NULL
);
INSERT OR IGNORE INTO run_spawns (run_id, attempted_at)
SELECT d.run_id, d.dispatched_at FROM run_dispatches d
JOIN command_states c ON c.run_id = d.run_id
WHERE c.status IN ('dispatching', 'running');
";
