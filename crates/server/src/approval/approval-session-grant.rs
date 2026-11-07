use markhor_contract::adapter::ApprovalAnswer;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::RunId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::approval::row::{SCOPE_COLUMNS, into_scope, journal_resolved, read_scope};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* delivery intent, kept apart from the confirmed resolution */
pub fn grant_state(answer: ApprovalAnswer) -> &'static str {
    match answer {
        ApprovalAnswer::AllowSession => "requested",
        ApprovalAnswer::Allow | ApprovalAnswer::Deny => "none",
    }
}

/* native reply written; false: not asked */
pub fn confirm_session_grant(
    conn: &Connection,
    meta: EnvironmentMeta,
    run_id: RunId,
    native_id: &str,
) -> Result<bool, OpError> {
    let at = now(conn)?;
    let raw = conn
        .query_row(
            &format!(
                "UPDATE approvals SET status = 'allowed_session', session_grant = 'confirmed'
                 WHERE run_id = ?1 AND native_id = ?2 AND status = 'allowed'
                   AND session_grant = 'requested' RETURNING {SCOPE_COLUMNS}"
            ),
            params![run_id.to_string(), native_id],
            read_scope,
        )
        .optional()?;
    let Some(raw) = raw else {
        tracing::debug!(%run_id, native_id, "ignored a session grant nobody asked for");

        return Ok(false);
    };

    journal_resolved(
        conn,
        meta,
        &at,
        &into_scope(raw)?,
        ApprovalStatus::AllowedSession,
    )?;

    Ok(true)
}

/* restart: unconfirmed stays a plain allow */
pub fn reconcile_session_grants(conn: &Connection) -> Result<usize, OpError> {
    Ok(conn.execute(
        "UPDATE approvals SET session_grant = 'unconfirmed' WHERE session_grant = 'requested'",
        [],
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::schema::APPROVALS_DDL;
    use crate::store::schema_session_grant::add_session_grant;

    fn conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();

        conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
        conn.execute_batch(APPROVALS_DDL).unwrap();
        add_session_grant(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO approvals (approval_id, conversation_id, command_id, run_id,
                native_id, tool_name, summary, status, requested_at, session_grant)
             VALUES ('a', 'c', 'm', 'r', 'n', 'Bash', 's', 'allowed', 't', 'requested')",
        )
        .unwrap();

        conn
    }

    fn state(conn: &Connection) -> (String, String) {
        conn.query_row("SELECT status, session_grant FROM approvals", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap()
    }

    #[test]
    fn only_a_session_answer_asks_to_remember() {
        assert_eq!(grant_state(ApprovalAnswer::AllowSession), "requested");
        assert_eq!(grant_state(ApprovalAnswer::Allow), "none");
        assert_eq!(grant_state(ApprovalAnswer::Deny), "none");
    }

    #[test]
    fn reconcile_marks_unfinished_grants_without_confirming_them() {
        let conn = conn();

        assert_eq!(reconcile_session_grants(&conn).unwrap(), 1);
        assert_eq!(
            state(&conn),
            ("allowed".to_owned(), "unconfirmed".to_owned())
        );
        assert_eq!(reconcile_session_grants(&conn).unwrap(), 0);
    }
}
