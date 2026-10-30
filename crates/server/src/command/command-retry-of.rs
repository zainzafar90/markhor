use markhor_contract::command::{CommandKind, CommandStatus, SubmitCommand};
use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::derived_id::{AFTER_FAILED, derive_command_id};
use crate::command::status::parse_status;
use crate::op_error::OpError;
use crate::queue::pause_owner::resume_run_end_of;
use crate::store::open::EnvironmentMeta;

const NOT_A_RETRY: &str = "retry_of must name the failed command this send retries";

fn failed_in_chat(
    tx: &Connection,
    conversation_id: ConversationId,
    original: CommandId,
) -> Result<bool, OpError> {
    let status: Option<String> = tx
        .query_row(
            "SELECT s.status FROM receipts r JOIN command_states s ON s.command_id = r.command_id
             WHERE r.command_id = ?1 AND r.conversation_id = ?2 AND r.kind = 'queue_next'",
            params![original.to_string(), conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(match status {
        Some(text) => matches!(
            parse_status(&text)?,
            CommandStatus::Failed | CommandStatus::Interrupted
        ),
        None => false,
    })
}

/* true: a pause was cleared */
pub fn resume_for_retry(
    tx: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    body: &SubmitCommand,
) -> Result<bool, OpError> {
    let Some(original) = body.retry_of else {
        return Ok(false);
    };

    if body.kind != CommandKind::QueueNext
        || derive_command_id(AFTER_FAILED, original) != body.command_id
        || !failed_in_chat(tx, conversation_id, original)?
    {
        return Err(OpError::invalid(NOT_A_RETRY));
    }

    Ok(resume_run_end_of(tx, meta, conversation_id, original)?.is_some())
}
