use markhor_contract::ids::CommandId;
use markhor_contract::stderr_redact::redact_line;
use rusqlite::Connection;

use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::run::steer::{requeue_steers, waiting_steers};

const MAX_REASON_CHARS: usize = 200;

/* never lost: queued first, with the reason */
pub fn record_steer_refused(
    conn: &Connection,
    scope: &RunScope,
    command_id: CommandId,
    reason: &str,
    at: &str,
) -> Result<(), OpError> {
    if !waiting_steers(conn, scope.run_id)?.contains(&command_id) {
        tracing::warn!(run_id = %scope.run_id, %command_id, "refused steer is not waiting; ignored");

        return Ok(());
    }

    let reason: String = redact_line(reason).chars().take(MAX_REASON_CHARS).collect();

    requeue_steers(conn, scope, &[command_id], at, Some(&reason))
}
