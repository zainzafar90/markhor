use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::ids::ConversationId;
use rusqlite::Connection;

use crate::command::derived_id::{AFTER_FAILED, derive_command_id};
use crate::op_error::OpError;
use crate::queue::pause_owner::resume_run_end_of;
use crate::store::open::EnvironmentMeta;

/* a retry names its failed run; its pause resumes only if that failure still blocks the chat */
pub fn resume_for_retry(
    tx: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    body: &SubmitCommand,
) -> Result<(), OpError> {
    let Some(original) = body.retry_of else {
        return Ok(());
    };

    if body.kind != CommandKind::QueueNext
        || derive_command_id(AFTER_FAILED, original) != body.command_id
    {
        return Err(OpError::invalid(
            "retry_of must name the failed command this send retries",
        ));
    }

    resume_run_end_of(tx, meta, conversation_id, original)?;

    Ok(())
}
