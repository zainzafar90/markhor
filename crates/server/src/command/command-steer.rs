use markhor_contract::command::SubmitCommand;
use markhor_contract::context_window::is_compact_command;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::active::active_statuses;
use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

/* B9, B13: only the live, started, unstopped run */
pub fn steerable_run(
    conn: &Connection,
    conversation_id: ConversationId,
    expected_run_id: Option<RunId>,
) -> Result<RunId, OpError> {
    let active: Option<(Option<String>, String, String)> = conn
        .query_row(
            concat!(
                "SELECT q.run_id, q.status, r.text FROM command_states q
             JOIN receipts r ON r.command_id = q.command_id
             WHERE q.conversation_id = ?1 AND q.status IN ",
                active_statuses!()
            ),
            params![conversation_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let mismatch = |message: &str| Err(OpError::rejected(ErrorCode::RunMismatch, message));

    let Some((Some(run_id), status, text)) = active else {
        return mismatch("the turn this steer was for has ended; nothing was stored");
    };
    let run_id = RunId(parse_uuid(&run_id)?);

    if Some(run_id) != expected_run_id {
        return mismatch("expected_run_id is not the active run; nothing was stored");
    }

    if status != "running" {
        return mismatch("the turn has not started yet; nothing was stored");
    }

    if stop_requested(conn, run_id)? {
        return mismatch("the turn is stopping; nothing was stored");
    }

    if is_compact_command(&text) {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "the agent cannot take a steer while it compacts; nothing was stored",
        ));
    }

    Ok(run_id)
}

fn stop_requested(conn: &Connection, run_id: RunId) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM receipts WHERE kind = 'interrupt' AND expected_run_id = ?1)",
        params![run_id.to_string()],
        |row| row.get(0),
    )?)
}

/* steer text rules match queue_next, plus a run */
pub fn validate_steer_shape(body: &SubmitCommand) -> Result<(), OpError> {
    if body.text.trim().is_empty() {
        return Err(OpError::invalid("steer needs non-empty text"));
    }

    if body.expected_run_id.is_none() {
        return Err(OpError::invalid("steer needs expected_run_id"));
    }

    if !body.attachments.is_empty() || body.images_as_files {
        return Err(OpError::invalid(
            "steer is text only; send attachments as a new message",
        ));
    }

    if is_compact_command(&body.text) {
        return Err(OpError::invalid(
            "a slash command needs its own turn; send it as a new message",
        ));
    }

    Ok(())
}
