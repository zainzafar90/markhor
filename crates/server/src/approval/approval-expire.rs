use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::{ApprovalId, RunId};
use rusqlite::Connection;

use crate::approval::row::{RawScope, SCOPE_COLUMNS, into_scope, journal_resolved, read_scope};
use crate::approval::status::status_text;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* a run that ended can't be answered */
pub fn expire_run_approvals(
    conn: &Connection,
    meta: EnvironmentMeta,
    run_id: RunId,
) -> Result<usize, OpError> {
    expire_where(
        conn,
        meta,
        "status = 'pending' AND run_id = ?2",
        vec![run_id.to_string()],
    )
}

pub fn expire_all_pending(conn: &Connection, meta: EnvironmentMeta) -> Result<usize, OpError> {
    expire_where(conn, meta, "status = 'pending'", Vec::new())
}

/* the adapter left before the answer reached it */
pub fn expire_undelivered(
    conn: &Connection,
    meta: EnvironmentMeta,
    approval_id: ApprovalId,
    decided: ApprovalStatus,
) -> Result<usize, OpError> {
    expire_where(
        conn,
        meta,
        "approval_id = ?2 AND status = ?3",
        vec![approval_id.to_string(), status_text(decided).to_owned()],
    )
}

fn expire_where(
    conn: &Connection,
    meta: EnvironmentMeta,
    filter: &str,
    filter_values: Vec<String>,
) -> Result<usize, OpError> {
    let at = now(conn)?;
    let mut values = vec![at.clone()];

    values.extend(filter_values);

    let sql = format!(
        "UPDATE approvals SET status = 'expired', resolved_at = ?1,
             session_grant = CASE session_grant WHEN 'requested' THEN 'unconfirmed'
                             ELSE session_grant END
         WHERE {filter} RETURNING {SCOPE_COLUMNS}"
    );
    let raw = collect(conn, &sql, values)?;
    let mut scopes = Vec::new();

    for row in raw {
        scopes.push(into_scope(row)?);
    }

    scopes.sort_by_key(|scope| scope.approval_id);

    for scope in &scopes {
        journal_resolved(conn, meta, &at, scope, ApprovalStatus::Expired)?;
    }

    Ok(scopes.len())
}

fn collect(conn: &Connection, sql: &str, values: Vec<String>) -> Result<Vec<RawScope>, OpError> {
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map(rusqlite::params_from_iter(values), read_scope)?;
    let mut raw = Vec::new();

    for row in rows {
        raw.push(row?);
    }

    Ok(raw)
}
