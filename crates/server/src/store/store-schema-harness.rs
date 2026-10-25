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
