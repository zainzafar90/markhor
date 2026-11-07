use rusqlite::Connection;

use crate::op_error::OpError;

/* v52; old rows were never asked; safe twice */
const COLUMN_DDL: &str = "ALTER TABLE approvals ADD COLUMN session_grant TEXT NOT NULL
    DEFAULT 'none' CHECK (session_grant IN ('none', 'requested', 'confirmed', 'unconfirmed'));";

pub fn add_session_grant(conn: &Connection) -> Result<(), OpError> {
    let has_column: bool = conn.query_row(
        "SELECT COUNT(*) > 0 FROM pragma_table_info('approvals') WHERE name = 'session_grant'",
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

    #[test]
    fn old_rows_read_as_never_asked_and_the_check_holds() {
        let conn = Connection::open_in_memory().unwrap();

        conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
        conn.execute_batch(APPROVALS_DDL).unwrap();
        conn.execute_batch(
            "INSERT INTO approvals (approval_id, conversation_id, command_id, run_id,
                native_id, tool_name, summary, status, requested_at)
             VALUES ('a', 'c', 'm', 'r', 'n', 'Bash', 's', 'pending', 't')",
        )
        .unwrap();
        add_session_grant(&conn).unwrap();
        add_session_grant(&conn).unwrap();

        let state: String = conn
            .query_row("SELECT session_grant FROM approvals", [], |row| row.get(0))
            .unwrap();

        assert_eq!(state, "none");
        assert!(
            conn.execute("UPDATE approvals SET session_grant = 'maybe'", [])
                .is_err()
        );
    }
}
