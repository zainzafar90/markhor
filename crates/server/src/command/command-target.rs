use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::command::{CommandKind, SubmitCommand};
use zenro_contract::ids::{ConversationId, RunId};
use zenro_contract::reply::ErrorCode;

use crate::command::receipt::parse_uuid;
use crate::journal::append::to_u64;
use crate::op_error::OpError;

pub fn validate_shape(body: &SubmitCommand, can_interrupt: bool) -> Result<(), OpError> {
    match body.kind {
        CommandKind::Steer => Err(OpError::rejected(
            ErrorCode::Unsupported,
            "steer is not supported in wave 1; nothing was stored",
        )),
        CommandKind::QueueNext if body.text.trim().is_empty() => {
            Err(OpError::invalid("queue_next needs non-empty text"))
        }
        CommandKind::QueueNext if body.expected_run_id.is_some() => Err(OpError::invalid(
            "queue_next must not carry expected_run_id",
        )),
        CommandKind::Interrupt if !can_interrupt => Err(OpError::rejected(
            ErrorCode::Unsupported,
            "this adapter cannot interrupt; nothing was stored",
        )),
        CommandKind::Interrupt if body.expected_run_id.is_none() => {
            Err(OpError::invalid("interrupt needs expected_run_id"))
        }
        CommandKind::Interrupt if !body.text.is_empty() => {
            Err(OpError::invalid("interrupt must not carry text"))
        }
        _ => Ok(()),
    }
}

pub struct ConversationRow {
    pub cwd: String,
    pub default_model: String,
    pub next_queue_position: u64,
}

pub fn load_conversation(
    conn: &Connection,
    id: ConversationId,
) -> Result<ConversationRow, OpError> {
    let row = conn
        .query_row(
            "SELECT cwd, default_model, next_queue_position FROM conversations
             WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get::<_, i64>(2)?)),
        )
        .optional()?;

    let Some((cwd, default_model, position)) = row else {
        return Err(OpError::not_found(
            "conversation not found; nothing was stored",
        ));
    };

    Ok(ConversationRow {
        cwd,
        default_model,
        next_queue_position: to_u64(position)?,
    })
}

pub fn active_run_matching(
    conn: &Connection,
    conversation_id: ConversationId,
    body: &SubmitCommand,
) -> Result<RunId, OpError> {
    let active: Option<String> = conn
        .query_row(
            "SELECT run_id FROM command_states WHERE conversation_id = ?1
             AND status IN ('dispatching', 'running')",
            params![conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?
        .flatten();

    let active = active.map(|id| parse_uuid(&id).map(RunId)).transpose()?;

    match (active, body.expected_run_id) {
        (Some(active), Some(expected)) if active == expected => Ok(active),
        _ => Err(OpError::rejected(
            ErrorCode::RunMismatch,
            "expected_run_id is not the active run",
        )),
    }
}
