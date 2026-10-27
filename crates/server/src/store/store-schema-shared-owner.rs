/* v43; one row per server process, so a replaced one keeps its row */
pub const SHARED_OWNER_DDL: &str = "
CREATE TABLE shared_processes_v43 (
    process_group INTEGER NOT NULL CHECK (process_group > 1),
    start_marker TEXT NOT NULL CHECK (start_marker <> ''),
    harness TEXT NOT NULL,
    PRIMARY KEY (process_group, start_marker)
);

INSERT INTO shared_processes_v43 (process_group, start_marker, harness)
SELECT process_group, start_marker, harness FROM shared_processes WHERE true
ON CONFLICT (process_group, start_marker) DO NOTHING;

DROP TABLE shared_processes;

ALTER TABLE shared_processes_v43 RENAME TO shared_processes;
";
