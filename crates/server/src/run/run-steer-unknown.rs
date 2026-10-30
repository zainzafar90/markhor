use markhor_contract::event::Event;
use markhor_contract::ids::CommandId;
use rusqlite::{Connection, params};

use crate::journal::append::{NewEvent, append};
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::run::steer::waiting_steers;

pub const UNCONFIRMED: &str = "steer delivery was not confirmed before the run became unknown";

/* the agent may still run it: never requeued */
pub fn record_steer_unknown(
    conn: &Connection,
    scope: &RunScope,
    command_id: CommandId,
    reason: &str,
    at: &str,
) -> Result<(), OpError> {
    if !waiting_steers(conn, scope.run_id)?.contains(&command_id) {
        tracing::warn!(run_id = %scope.run_id, %command_id, "unknown steer is not waiting; ignored");

        return Ok(());
    }

    mark_unknown_steers(conn, scope, &[command_id], at, reason)
}

pub fn mark_unknown_steers(
    conn: &Connection,
    scope: &RunScope,
    steers: &[CommandId],
    at: &str,
    reason: &str,
) -> Result<(), OpError> {
    for command_id in steers {
        conn.execute(
            "UPDATE command_states SET status = 'dispatch_unknown'
             WHERE command_id = ?1 AND status = 'steering'",
            params![command_id.to_string()],
        )?;

        /* no run_id; a steer owns no run */
        let event = NewEvent {
            conversation_id: scope.conversation_id,
            run_id: None,
            command_id: Some(*command_id),
            event: Event::RunDispatchUnknown {
                reason: reason.to_owned(),
            },
        };

        append(conn, scope.meta, at, event)?;
    }

    Ok(())
}
