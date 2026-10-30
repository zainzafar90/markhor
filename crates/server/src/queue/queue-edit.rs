use markhor_contract::block::user_block_id;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::queue_edit::EditCommand;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::OkReply;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::command::status::parse_status;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;

pub struct QueuedCommand {
    pub conversation_id: ConversationId,
    pub status: CommandStatus,
    pub text: String,
}

pub fn load_queued(conn: &Connection, command_id: CommandId) -> Result<QueuedCommand, OpError> {
    let row = conn
        .query_row(
            "SELECT s.conversation_id, s.status, COALESCE(s.edited_text, r.text)
             FROM command_states s JOIN receipts r ON r.command_id = s.command_id
             WHERE s.command_id = ?1 AND r.kind IN ('queue_next', 'steer')",
            params![command_id.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get(2)?,
                ))
            },
        )
        .optional()?;

    let Some((conversation_id, status, text)) = row else {
        return Err(OpError::not_found("no queued execution with that id"));
    };

    Ok(QueuedCommand {
        conversation_id: ConversationId(parse_uuid(&conversation_id)?),
        status: parse_status(&status)?,
        text,
    })
}

pub fn require_queued(command: &QueuedCommand) -> Result<(), OpError> {
    if command.status != CommandStatus::Queued {
        return Err(OpError::invalid(
            "only a queued message can change; this one already started",
        ));
    }

    Ok(())
}

/* another tab's different text must not read as success */
pub fn require_same_text(command: &QueuedCommand, text: &str) -> Result<(), OpError> {
    if command.text != text {
        return Err(OpError::rejected(
            ErrorCode::CommandIdConflict,
            "this message was already sent now with different text",
        ));
    }

    Ok(())
}

/* the turn sends this text, the block shows it */
pub fn apply_edit(conn: &Connection, command_id: CommandId, text: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE command_states SET edited_text = ?2 WHERE command_id = ?1",
        params![command_id.to_string(), text],
    )?;
    conn.execute(
        "UPDATE blocks SET text = ?2 WHERE block_id = ?1",
        params![user_block_id(command_id).0, text],
    )?;

    Ok(())
}

/* the same text again journals nothing */
pub async fn edit_command(
    store: &Store,
    command_id: CommandId,
    body: EditCommand,
) -> Result<OkReply, OpError> {
    if body.text.trim().is_empty() {
        return Err(OpError::invalid("an edited message needs text"));
    }

    let meta = store.meta();

    store
        .write(move |tx| {
            let command = load_queued(tx, command_id)?;

            refuse_if_leaving(tx, command.conversation_id)?;

            if command.text == body.text {
                return Ok(());
            }

            require_queued(&command)?;
            apply_edit(tx, command_id, &body.text)?;

            let event = NewEvent {
                conversation_id: command.conversation_id,
                run_id: None,
                command_id: Some(command_id),
                event: Event::CommandEdited { text: body.text },
            };

            append(tx, meta, &now(tx)?, event)?;

            Ok(())
        })
        .await?;

    Ok(OkReply {
        environment_id: meta.environment_id,
    })
}
