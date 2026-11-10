use rusqlite::Connection;

use crate::op_error::OpError;

/* one row per process group we started */
pub const V_OWNED_PROCESSES: i64 = 65;

const OWNED_PROCESSES_DDL: &str = "
CREATE TABLE IF NOT EXISTS owned_processes (
    process_group INTEGER NOT NULL CHECK (process_group > 1),
    start_marker TEXT NOT NULL CHECK (start_marker <> ''),
    kind TEXT NOT NULL CHECK (kind IN ('terminal', 'shared', 'script')),
    owner TEXT CHECK ((kind = 'terminal') = (owner IS NULL)),
    PRIMARY KEY (process_group, start_marker)
) WITHOUT ROWID;
";

/* stricter kinds first: they win a clash */
const COPY_SHARED: &str = "
INSERT INTO owned_processes (process_group, start_marker, kind, owner)
SELECT process_group, start_marker, 'shared', harness FROM shared_processes
WHERE process_group > 1 AND start_marker <> ''
ON CONFLICT (process_group, start_marker) DO NOTHING;
DROP TABLE shared_processes;
";

const COPY_SCRIPTS: &str = "
INSERT INTO owned_processes (process_group, start_marker, kind, owner)
SELECT process_group, start_marker, 'script', run_id FROM script_runs
WHERE process_group > 1 AND start_marker <> ''
ON CONFLICT (process_group, start_marker) DO NOTHING;
ALTER TABLE script_runs DROP COLUMN process_group;
ALTER TABLE script_runs DROP COLUMN start_marker;
";

const COPY_TERMINALS: &str = "
INSERT INTO owned_processes (process_group, start_marker, kind, owner)
SELECT process_group, start_marker, 'terminal', NULL FROM terminal_groups
WHERE process_group > 1 AND start_marker <> ''
ON CONFLICT (process_group, start_marker) DO NOTHING;
DROP TABLE terminal_groups;
";

fn has_table(conn: &Connection, table: &str) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) > 0 FROM sqlite_schema WHERE type = 'table' AND name = ?1",
        [table],
        |row| row.get(0),
    )?)
}

fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) > 0 FROM pragma_table_info(?1) WHERE name = ?2",
        [table, column],
        |row| row.get(0),
    )?)
}

/* safe twice; copies before each drop */
pub fn add_owned_processes(conn: &Connection) -> Result<(), OpError> {
    conn.execute_batch(OWNED_PROCESSES_DDL)?;

    if has_table(conn, "shared_processes")? {
        conn.execute_batch(COPY_SHARED)?;
    }

    if has_column(conn, "script_runs", "process_group")? {
        conn.execute_batch(COPY_SCRIPTS)?;
    }

    if has_table(conn, "terminal_groups")? {
        conn.execute_batch(COPY_TERMINALS)?;
    }

    Ok(())
}

#[cfg(test)]
#[path = "store-schema-owned-processes-tests.rs"]
mod tests;
