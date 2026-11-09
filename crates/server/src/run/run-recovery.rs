use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::{CommandId, ConversationId, RunId};

use crate::approval::expire::expire_all_pending;
use crate::approval::session_grant::reconcile_session_grants;
use crate::command::active::active_statuses;
use crate::command::receipt::parse_uuid;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::process::record::current_process;
use crate::process::spawn_attempt::spawn_attempted;
use crate::question::expire::expire_all_pending_questions;
use crate::queue::state::pause_queue;
use crate::run::record::{RunOutcome, RunScope, record_end, record_end_keeping_process};
use crate::run::recovery_tools::close_open_tools;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
use rusqlite::Connection;

pub const RECOVERY_REASON: &str = "server restarted before the run was confirmed";
pub const NOT_STARTED_BOOT_ERROR: &str = "server restarted before the agent was started";
pub const RECOVERED_PAUSE: &str = "recovered after restart";

/* dispatch step 5: never re-sent, only marked */
pub async fn recover_unconfirmed_runs(store: &Store) -> Result<Vec<RunScope>, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            let mut statement = tx.prepare(concat!(
                "SELECT command_id, conversation_id, run_id FROM command_states
                 WHERE status IN ",
                active_statuses!(),
                " ORDER BY queue_position"
            ))?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })?;
            let mut scopes = Vec::new();

            for row in rows {
                scopes.push(claimed_scope(meta, row?)?);
            }

            drop(statement);

            let at = now(tx)?;

            let mut unknown = Vec::new();

            for scope in scopes {
                if never_spawned(tx, &scope)? {
                    record_end(tx, &scope, not_started())?;

                    continue;
                }

                pause_queue(tx, meta, &at, scope.conversation_id, RECOVERED_PAUSE)?;

                close_open_tools(tx, &scope)?;

                let outcome = RunOutcome::Unknown {
                    reason: RECOVERY_REASON.to_owned(),
                };

                /* boot sweep forgot every group confirmed gone */
                match current_process(tx, scope.run_id)? {
                    Some(_) => {
                        tracing::warn!(run_id = %scope.run_id, "agent group not confirmed gone; ownership kept");

                        record_end_keeping_process(tx, &scope, outcome)?
                    }
                    None => record_end(tx, &scope, outcome)?,
                }

                unknown.push(scope);
            }

            expire_all_pending(tx, meta)?;
            reconcile_session_grants(tx)?;
            expire_all_pending_questions(tx, meta)?;

            Ok(unknown)
        })
        .await
}

/* no spawn attempt row: the crash came first */
fn never_spawned(tx: &Connection, scope: &RunScope) -> Result<bool, OpError> {
    let dispatched: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM run_dispatches WHERE run_id = ?1)",
        [scope.run_id.to_string()],
        |row| row.get(0),
    )?;

    /* legacy runs have no dispatch row: unknown */
    Ok(dispatched
        && !spawn_attempted(tx, scope.run_id)?
        && current_process(tx, scope.run_id)?.is_none())
}

fn not_started() -> RunOutcome {
    tracing::info!("run never reached the agent; marked not started at boot");

    RunOutcome::Ended {
        status: RunEndStatus::Failed,
        error: Some(NOT_STARTED_BOOT_ERROR.to_owned()),
        reason: None,
    }
}

pub type ClaimedRow = (String, String, Option<String>);

/* command_id, conversation_id, run_id */
pub fn claimed_scope(meta: EnvironmentMeta, row: ClaimedRow) -> Result<RunScope, OpError> {
    let (command_id, conversation_id, run_id) = row;
    let run_id = run_id.ok_or_else(|| {
        OpError::Persistence(format!("claimed command {command_id} has no run_id"))
    })?;

    Ok(RunScope {
        meta,
        conversation_id: ConversationId(parse_uuid(&conversation_id)?),
        command_id: CommandId(parse_uuid(&command_id)?),
        run_id: RunId(parse_uuid(&run_id)?),
    })
}
