use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, NativeSessionId};
use markhor_contract::reconcile::ReconcileRequest;
use rusqlite::{Connection, OptionalExtension, params};

use crate::account::spawn::config_dir;
use crate::command::receipt::parse_uuid;
use crate::handoff::key::AgentKey;
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::run::recovery::claimed_scope;
use crate::store::open::EnvironmentMeta;

#[derive(Debug, Clone)]
pub struct PendingReconcile {
    pub scope: RunScope,
    pub harness: Harness,
    pub request: ReconcileRequest,
}

enum Loaded {
    Ready(Box<PendingReconcile>),
    NoDispatch,
    SessionUnknown,
    AccountFolderGone,
}

/* runs claimed before v4 lack dispatch facts */
pub fn pending_reconciles(
    conn: &Connection,
    meta: EnvironmentMeta,
) -> Result<Vec<PendingReconcile>, OpError> {
    let mut pending = Vec::new();

    for scope in unreconciled_runs(conn, meta)? {
        match load_request(conn, &scope)? {
            Loaded::Ready(found) => pending.push(*found),
            Loaded::NoDispatch => tracing::warn!(
                run_id = %scope.run_id,
                "no dispatch record; left dispatch_unknown for the user"
            ),
            Loaded::SessionUnknown => tracing::warn!(
                run_id = %scope.run_id,
                "recovery session unknown; left dispatch_unknown for the user"
            ),
            Loaded::AccountFolderGone => tracing::warn!(
                run_id = %scope.run_id,
                "account folder unavailable; left dispatch_unknown for the user"
            ),
        }
    }

    Ok(pending)
}

/* a crash may have cut a reconcile short */
fn unreconciled_runs(conn: &Connection, meta: EnvironmentMeta) -> Result<Vec<RunScope>, OpError> {
    /* unresolved steers have no separate native run */
    let mut statement = conn.prepare(
        "SELECT c.command_id, c.conversation_id, c.run_id FROM command_states c
         WHERE c.status = 'dispatch_unknown' AND NOT EXISTS (
             SELECT 1 FROM journal j WHERE j.command_id = c.command_id AND j.type = 'run.reconciled')
         AND (c.run_id IS NOT NULL OR (c.steer_run_id IS NULL AND NOT EXISTS (
             SELECT 1 FROM receipts r WHERE r.command_id = c.command_id AND r.kind = 'steer')))
         ORDER BY c.queue_position",
    )?;

    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    let mut scopes = Vec::new();

    for row in rows {
        scopes.push(claimed_scope(meta, row?)?);
    }

    Ok(scopes)
}

fn load_request(conn: &Connection, scope: &RunScope) -> Result<Loaded, OpError> {
    /* a fresh retry's values replace the lost attempt's */
    let row = conn
        .query_row(
            "SELECT COALESCE(d.harness, r.harness), r.cwd,
                    COALESCE(CASE WHEN t.run_id IS NULL THEN i.sent_text ELSE t.sent_text END,
                             q.edited_text, r.text),
                    COALESCE((SELECT json_extract(j.envelope, '$.data.native_session_id')
                              FROM journal j
                              WHERE j.command_id = d.command_id AND j.type = 'run.started'
                                AND j.run_id = d.run_id
                              ORDER BY j.seq DESC LIMIT 1),
                             t.recovery_session_id, d.recovery_session_id),
                    d.dispatched_at, COALESCE(t.resume, d.resume), d.account_id,
                    EXISTS (SELECT 1 FROM journal j WHERE j.command_id = d.command_id
                            AND j.type = 'run.started' AND j.run_id = d.run_id)
             FROM run_dispatches d JOIN receipts r ON r.command_id = d.command_id
             LEFT JOIN run_inputs i ON i.run_id = d.run_id
             LEFT JOIN run_retries t ON t.run_id = d.run_id
             LEFT JOIN command_states q ON q.command_id = d.command_id
             WHERE d.run_id = ?1 AND d.command_id = ?2",
            params![scope.run_id.to_string(), scope.command_id.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, bool>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, bool>(7)?,
                ))
            },
        )
        .optional()?;

    let Some((harness, cwd, prompt, session, dispatched_at, resume, account, started)) = row else {
        return Ok(Loaded::NoDispatch);
    };

    let Some(session) = session else {
        return Ok(Loaded::SessionUnknown);
    };

    let agent = AgentKey::from_columns(&harness, None, account)?;
    let config_dir = config_dir(conn, agent.account)?;

    /* missing folder reads as no history, falsely never-started */
    if config_dir.as_ref().is_some_and(|dir| !dir.is_dir()) {
        return Ok(Loaded::AccountFolderGone);
    }

    Ok(Loaded::Ready(Box::new(PendingReconcile {
        scope: *scope,
        harness: agent.harness,
        request: ReconcileRequest {
            run_id: scope.run_id,
            native_session_id: NativeSessionId(session),
            cwd,
            prompt,
            dispatched_at,
            resume,
            started,
            steers: steers_of_run(conn, scope)?,
            shown_text: shown_text(conn, scope)?,
            config_dir,
            transcript_boundary: boundary_of(conn, scope)?,
        },
    })))
}

fn boundary_of(conn: &Connection, scope: &RunScope) -> Result<Option<u64>, OpError> {
    let stored: Option<i64> = conn
        .query_row(
            "SELECT boundary FROM run_transcript_boundaries WHERE run_id = ?1",
            params![scope.run_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(stored.and_then(|boundary| u64::try_from(boundary).ok()))
}

/* run's steers; only these explain extra user input */
fn steers_of_run(conn: &Connection, scope: &RunScope) -> Result<Vec<CommandId>, OpError> {
    let mut statement = conn.prepare(
        "SELECT q.command_id FROM command_states q JOIN receipts r ON r.command_id = q.command_id
         WHERE q.command_id != ?2 AND COALESCE(q.steer_run_id, r.expected_run_id) = ?1
           AND (q.steer_run_id IS NOT NULL OR r.kind = 'steer')
         ORDER BY r.seq",
    )?;

    let rows = statement.query_map(
        params![scope.run_id.to_string(), scope.command_id.to_string()],
        |row| row.get::<_, String>(0),
    )?;

    let mut steers = Vec::new();

    for row in rows {
        steers.push(CommandId(parse_uuid(&row?)?));
    }

    Ok(steers)
}

/* recovery adds only what the chat lacks */
fn shown_text(conn: &Connection, scope: &RunScope) -> Result<String, OpError> {
    Ok(conn.query_row(
        "SELECT COALESCE(group_concat(text, ''), '') FROM (
             SELECT text FROM blocks WHERE run_id = ?1 AND kind = 'assistant_text'
             ORDER BY ordinal)",
        params![scope.run_id.to_string()],
        |row| row.get(0),
    )?)
}
