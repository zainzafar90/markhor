use markhor_contract::ids::{CommandId, ConversationId, RunId};

use crate::approval::expire::expire_all_pending;
use crate::command::active::active_statuses;
use crate::command::receipt::parse_uuid;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::question::expire::expire_all_pending_questions;
use crate::queue::state::pause_queue;
use crate::run::record::{RunOutcome, RunScope, record_end};
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

pub const RECOVERY_REASON: &str = "server restarted before the run was confirmed";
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

            for scope in &scopes {
                pause_queue(tx, meta, &at, scope.conversation_id, RECOVERED_PAUSE)?;

                let outcome = RunOutcome::Unknown {
                    reason: RECOVERY_REASON.to_owned(),
                };

                record_end(tx, scope, outcome)?;
            }

            expire_all_pending(tx, meta)?;
            expire_all_pending_questions(tx, meta)?;

            Ok(scopes)
        })
        .await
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
