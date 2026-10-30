use markhor_contract::ids::{QuestionId, RunId};
use markhor_contract::question::QuestionStatus;
use rusqlite::Connection;

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::question::row::{
    RawScope, SCOPE_COLUMNS, into_scope, journal_answered, read_scope, status_text,
};
use crate::store::open::EnvironmentMeta;

/* a run that ended can't be answered */
pub fn expire_run_questions(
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

pub fn expire_all_pending_questions(
    conn: &Connection,
    meta: EnvironmentMeta,
) -> Result<usize, OpError> {
    expire_where(conn, meta, "status = 'pending'", Vec::new())
}

/* the adapter left before the answer reached it */
pub fn expire_undelivered(
    conn: &Connection,
    meta: EnvironmentMeta,
    question_id: QuestionId,
    answered: QuestionStatus,
) -> Result<usize, OpError> {
    expire_where(
        conn,
        meta,
        "question_id = ?2 AND status = ?3",
        vec![question_id.to_string(), status_text(answered).to_owned()],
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
        "UPDATE questions SET status = 'expired', answered_at = ?1 WHERE {filter}
         RETURNING {SCOPE_COLUMNS}"
    );
    let raw = collect(conn, &sql, values)?;
    let mut scopes = Vec::new();

    for row in raw {
        scopes.push(into_scope(row)?);
    }

    scopes.sort_by_key(|scope| scope.question_id);

    for scope in &scopes {
        journal_answered(conn, meta, &at, scope, QuestionStatus::Expired)?;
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
