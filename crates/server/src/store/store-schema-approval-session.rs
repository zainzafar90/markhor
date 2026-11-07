use rusqlite::Connection;

use crate::op_error::OpError;

const PATCH_STATUS_CHECK: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, '''allowed'', ''denied''', '''allowed'', ''allowed_session'', ''denied''')
WHERE type = 'table' AND name = 'approvals';
";

const PATCHED: &str = "
SELECT COUNT(*) FROM sqlite_schema
WHERE type = 'table' AND name = 'approvals' AND sql LIKE '%allowed_session%'
";

/* default 0: old rows were never rememberable */
const COLUMN_DDL: &str =
    "ALTER TABLE approvals ADD COLUMN can_allow_session INTEGER NOT NULL DEFAULT 0;";

/* v50; safe to run twice */
pub fn allow_approval_session(conn: &Connection) -> Result<(), OpError> {
    let version: i64 = conn.query_row("PRAGMA schema_version", [], |row| row.get(0))?;

    conn.execute_batch("PRAGMA writable_schema = ON")?;

    let patched = conn
        .execute_batch(PATCH_STATUS_CHECK)
        .and_then(|()| conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 1)));

    conn.execute_batch("PRAGMA writable_schema = OFF")?;
    patched?;

    let tables: i64 = conn.query_row(PATCHED, [], |row| row.get(0))?;

    if tables != 1 {
        return Err(OpError::Persistence(
            "approval status check still refuses allowed_session after the v50 patch".to_owned(),
        ));
    }

    let has_column: bool = conn.query_row(
        "SELECT COUNT(*) > 0 FROM pragma_table_info('approvals') WHERE name = 'can_allow_session'",
        [],
        |row| row.get(0),
    )?;

    if !has_column {
        conn.execute_batch(COLUMN_DDL)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::schema::APPROVALS_DDL;

    const ROW: &str = "INSERT INTO approvals (approval_id, conversation_id, command_id, run_id,
        native_id, tool_name, summary, status, requested_at)
        VALUES ('a', 'c', 'm', 'r', 'n', 'Bash', 's', ?1, 't')";

    fn migrated() -> Connection {
        let conn = Connection::open_in_memory().unwrap();

        conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
        conn.execute_batch(APPROVALS_DDL).unwrap();
        allow_approval_session(&conn).unwrap();

        conn
    }

    #[test]
    fn the_status_check_accepts_allowed_session_after_the_patch() {
        let conn = migrated();

        assert!(conn.execute(ROW, ["allowed_session"]).is_ok());
    }

    #[test]
    fn the_status_check_still_refuses_unknown_statuses() {
        assert!(migrated().execute(ROW, ["always"]).is_err());
    }

    #[test]
    fn old_rows_read_as_not_rememberable() {
        let conn = migrated();

        conn.execute(ROW, ["pending"]).unwrap();

        let flag: bool = conn
            .query_row("SELECT can_allow_session FROM approvals", [], |row| {
                row.get(0)
            })
            .unwrap();

        assert!(!flag);
    }
}
