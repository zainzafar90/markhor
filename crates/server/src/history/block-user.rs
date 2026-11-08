use markhor_contract::attachment::{AttachmentKind, AttachmentRef};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use markhor_contract::reconcile::RecoveryNote;
use rusqlite::Connection;

use crate::attachment::link::linked_claimed_by;
use crate::attachment::row::claimed_by;
use crate::command::status::parse_status;
use crate::history::block_row::required;
use crate::op_error::OpError;

pub fn recovery_note(
    outcome: Option<String>,
    evidence: Option<String>,
    block_id: &str,
) -> Result<Option<RecoveryNote>, OpError> {
    match (outcome, evidence) {
        (None, None) => Ok(None),
        (Some(outcome), Some(evidence)) => Ok(Some(RecoveryNote {
            outcome: serde_json::from_value(serde_json::Value::String(outcome)).map_err(|_| {
                OpError::Persistence(format!("block {block_id} has an unknown recovery outcome"))
            })?,
            evidence,
        })),
        _ => Err(OpError::Persistence(format!(
            "block {block_id} has half a recovery note"
        ))),
    }
}

/* imported messages have no command; they were sent */
pub fn user_status(
    command: Option<&str>,
    status: Option<String>,
    id: &str,
) -> Result<CommandStatus, OpError> {
    match (command, status) {
        (None, None) => Ok(CommandStatus::Completed),
        (_, status) => parse_status(&required(status, id)?),
    }
}

/* NULL: the message carries none */
pub fn stored_attachments(json: Option<String>) -> Result<Vec<AttachmentRef>, OpError> {
    match json {
        Some(json) => Ok(serde_json::from_str(&json)?),
        None => Ok(Vec::new()),
    }
}

/* blocks stored before the field lack it; the claim still has it */
pub fn restore_as_file(
    conn: &Connection,
    command_id: Option<CommandId>,
    refs: &mut [AttachmentRef],
) -> Result<(), OpError> {
    let unmarked = |each: &AttachmentRef| each.kind == AttachmentKind::Image && !each.as_file;

    let Some(command_id) = command_id.filter(|_| refs.iter().any(unmarked)) else {
        return Ok(());
    };
    let mut claims = claimed_by(conn, command_id)?;

    claims.extend(linked_claimed_by(conn, command_id)?);

    for each in refs.iter_mut().filter(|each| unmarked(each)) {
        each.as_file = claims
            .iter()
            .any(|row| row.as_file && row.reference.attachment_id == each.attachment_id);
    }

    Ok(())
}

#[cfg(test)]
#[path = "block-as-file-tests.rs"]
mod as_file_tests;
