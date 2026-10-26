use rusqlite::Connection;

use crate::op_error::OpError;

const PATCH_HARNESS_CHECKS: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, '''opencode'', ''fake''', '''opencode'', ''pi'', ''fake''')
WHERE type = 'table' AND name IN ('conversations', 'projects');
";

const PATCHED: &str = "
SELECT COUNT(*) FROM sqlite_schema
WHERE type = 'table' AND name IN ('conversations', 'projects') AND sql LIKE '%''pi''%'
";

/* v10; widening a CHECK needs no table rebuild */
pub fn allow_pi_harness(conn: &Connection) -> Result<(), OpError> {
    let version: i64 = conn.query_row("PRAGMA schema_version", [], |row| row.get(0))?;

    conn.execute_batch("PRAGMA writable_schema = ON")?;

    let patched = conn
        .execute_batch(PATCH_HARNESS_CHECKS)
        .and_then(|()| conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 1)));

    conn.execute_batch("PRAGMA writable_schema = OFF")?;
    patched?;

    let tables: i64 = conn.query_row(PATCHED, [], |row| row.get(0))?;

    if tables != 2 {
        return Err(OpError::Persistence(
            "harness checks still refuse pi after the v10 patch".to_owned(),
        ));
    }

    Ok(())
}

/* an acp chat names its agent; no other chat has one */
pub const ACP_AGENT_DDL: &str = "
ALTER TABLE conversations ADD COLUMN acp_agent TEXT
    CHECK ((harness = 'acp') = (acp_agent IS NOT NULL)
           AND (acp_agent IS NULL OR length(acp_agent) BETWEEN 1 AND 32));
";

const PATCH_ACP_CHECKS: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, '''pi'', ''fake''', '''pi'', ''acp'', ''fake''')
WHERE type = 'table' AND name IN ('conversations', 'projects');
";

const PATCHED_ACP: &str = "
SELECT COUNT(*) FROM sqlite_schema
WHERE type = 'table' AND name IN ('conversations', 'projects') AND sql LIKE '%''acp''%'
";

/* v38; the same CHECK widening, then the agent column */
pub fn allow_acp_harness(conn: &Connection) -> Result<(), OpError> {
    let version: i64 = conn.query_row("PRAGMA schema_version", [], |row| row.get(0))?;

    conn.execute_batch("PRAGMA writable_schema = ON")?;

    let patched = conn
        .execute_batch(PATCH_ACP_CHECKS)
        .and_then(|()| conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 1)));

    conn.execute_batch("PRAGMA writable_schema = OFF")?;
    patched?;

    let tables: i64 = conn.query_row(PATCHED_ACP, [], |row| row.get(0))?;

    if tables != 2 {
        return Err(OpError::Persistence(
            "harness checks still refuse acp after the v38 patch".to_owned(),
        ));
    }

    conn.execute_batch(ACP_AGENT_DDL)?;

    Ok(())
}
