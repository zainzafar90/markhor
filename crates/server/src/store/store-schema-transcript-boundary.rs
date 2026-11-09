pub const V_TRANSCRIPT_BOUNDARY: i64 = 63;

/* safe twice; old runs have no boundary */
pub const TRANSCRIPT_BOUNDARY_DDL: &str = "
CREATE TABLE IF NOT EXISTS run_transcript_boundaries (
    run_id TEXT PRIMARY KEY REFERENCES run_dispatches (run_id),
    boundary INTEGER NOT NULL
);
";
