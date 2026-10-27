use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::command::{CommandKind, SubmitCommand};
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, RunId};
use zenro_contract::reply::ErrorCode;

use crate::adapter_select::Adapters;
use crate::command::receipt::{parse_harness, parse_uuid};
use crate::command::steer::validate_steer_shape;
use crate::conversation::settings::valid_model_name;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::transfer::moves::refuse_if_leaving;

pub fn validate_shape(body: &SubmitCommand) -> Result<(), OpError> {
    if let Some(model) = &body.settings.model {
        valid_model_name(model)?;
    }

    let attached = !body.attachments.is_empty();

    match body.kind {
        CommandKind::Steer => validate_steer_shape(body),
        CommandKind::QueueNext if body.text.trim().is_empty() && !attached => Err(
            OpError::invalid("queue_next needs non-empty text or an attachment"),
        ),
        CommandKind::QueueNext if body.expected_run_id.is_some() => Err(OpError::invalid(
            "queue_next must not carry expected_run_id",
        )),
        CommandKind::Interrupt if body.expected_run_id.is_none() => {
            Err(OpError::invalid("interrupt needs expected_run_id"))
        }
        CommandKind::Interrupt if !body.text.is_empty() || attached => Err(OpError::invalid(
            "interrupt must not carry text or attachments",
        )),
        _ => Ok(()),
    }
}

pub fn validate_harness(
    adapters: &Adapters,
    harness: Harness,
    body: &SubmitCommand,
) -> Result<(), OpError> {
    let Some(adapter) = adapters.get(harness) else {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            format!(
                "harness {} is not enabled on this server; nothing was stored",
                harness.as_str()
            ),
        ));
    };
    let capabilities = adapter.capabilities();

    if body.kind == CommandKind::Interrupt && !capabilities.interrupt {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "this adapter cannot interrupt; nothing was stored",
        ));
    }

    if body.kind == CommandKind::Steer && !capabilities.steer {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "this agent cannot steer mid-turn; nothing was stored",
        ));
    }

    Ok(())
}

pub struct ConversationRow {
    pub harness: Harness,
    pub cwd: String,
    pub default_model: String,
    pub next_queue_position: u64,
    pub switching: bool,
}

pub fn load_conversation(
    conn: &Connection,
    id: ConversationId,
) -> Result<ConversationRow, OpError> {
    let row = conn
        .query_row(
            "SELECT cwd, default_model, next_queue_position, harness, pending_switch IS NOT NULL
             FROM conversations
             WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, bool>(4)?,
                ))
            },
        )
        .optional()?;

    let Some((cwd, default_model, position, harness, switching)) = row else {
        return Err(OpError::not_found(
            "conversation not found; nothing was stored",
        ));
    };

    refuse_if_leaving(conn, id)?;

    Ok(ConversationRow {
        harness: parse_harness(&harness)?,
        cwd,
        default_model,
        next_queue_position: to_u64(position)?,
        switching,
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
