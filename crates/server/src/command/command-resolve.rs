use std::sync::Arc;

use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, ResolveAction};
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::write::OkReply;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use tokio::sync::Notify;

use crate::command::derived_id::{AFTER_UNKNOWN, derive_command_id};
use crate::command::receipt::{find_receipt, parse_uuid};
use crate::command::status::{parse_status, set_status};
use crate::history::block_cancel_note::note_cancelled_unknown;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::queue::retire::retire_for_unknown_steer;
use crate::queue::state::{COMMAND_RESOLVED, resume_queue};
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;

enum Decision {
    Apply(CommandStatus),
    AlreadyDone,
}

fn decide(
    action: ResolveAction,
    status: CommandStatus,
    resolution: Option<&str>,
) -> Result<Decision, OpError> {
    match (action, status, resolution) {
        (ResolveAction::Cancel, CommandStatus::Queued | CommandStatus::DispatchUnknown, _) => {
            Ok(Decision::Apply(CommandStatus::Cancelled))
        }
        (ResolveAction::MarkDone, CommandStatus::DispatchUnknown, _) => {
            Ok(Decision::Apply(CommandStatus::Completed))
        }
        (ResolveAction::Cancel, CommandStatus::Cancelled, Some("cancel"))
        | (ResolveAction::MarkDone, CommandStatus::Completed, Some("mark_done")) => {
            Ok(Decision::AlreadyDone)
        }
        (ResolveAction::Cancel, ..) => Err(OpError::invalid(
            "cancel needs a queued or dispatch_unknown command",
        )),
        (ResolveAction::MarkDone, ..) => Err(OpError::invalid(
            "mark_done needs a dispatch_unknown command",
        )),
    }
}

pub async fn resolve_command(
    store: &Store,
    scheduler: Arc<Notify>,
    command_id: CommandId,
    action: ResolveAction,
) -> Result<OkReply, OpError> {
    let meta = store.meta();

    store
        .write_then(
            move |tx| apply_resolve(tx, meta, command_id, action, action_text(action)),
            move |_| scheduler.notify_one(),
        )
        .await?;

    Ok(OkReply {
        environment_id: meta.environment_id,
    })
}

/* label is the stored resolution */
pub fn apply_resolve(
    tx: &Transaction<'_>,
    meta: EnvironmentMeta,
    command_id: CommandId,
    action: ResolveAction,
    label: &str,
) -> Result<(), OpError> {
    let (conversation_id, status, resolution) = load_state(tx, command_id)?;

    refuse_if_leaving(tx, conversation_id)?;
    refuse_cancel_after_send_again(tx, command_id, action, status)?;

    let Decision::Apply(next) = decide(action, status, resolution.as_deref())? else {
        return Ok(());
    };

    let at = now(tx)?;

    retire_for_unknown_steer(tx, conversation_id, command_id)?;

    if action == ResolveAction::Cancel {
        note_cancelled_unknown(tx, command_id)?;
    }

    set_status(tx, command_id, next)?;
    tx.execute(
        "UPDATE command_states SET resolution = ?2 WHERE command_id = ?1",
        params![command_id.to_string(), label],
    )?;

    let event = NewEvent {
        conversation_id,
        run_id: None,
        command_id: Some(command_id),
        event: Event::CommandResolved { action },
    };

    append(tx, meta, &at, event)?;

    if status == CommandStatus::DispatchUnknown {
        resume_queue(tx, meta, &at, conversation_id, COMMAND_RESOLVED)?;
    }

    Ok(())
}

/* a replacement exists, so cancel is no repeat */
fn refuse_cancel_after_send_again(
    tx: &Transaction<'_>,
    command_id: CommandId,
    action: ResolveAction,
    status: CommandStatus,
) -> Result<(), OpError> {
    let replaced = find_receipt(tx, derive_command_id(AFTER_UNKNOWN, command_id))?.is_some();

    if replaced && matches!(action, ResolveAction::Cancel) && status == CommandStatus::Cancelled {
        return Err(OpError::invalid(
            "already sent again; the new message owns it",
        ));
    }

    Ok(())
}

fn action_text(action: ResolveAction) -> &'static str {
    match action {
        ResolveAction::Cancel => "cancel",
        ResolveAction::MarkDone => "mark_done",
    }
}

fn load_state(
    conn: &Connection,
    command_id: CommandId,
) -> Result<(ConversationId, CommandStatus, Option<String>), OpError> {
    let row = conn
        .query_row(
            "SELECT s.conversation_id, s.status, s.resolution FROM command_states s
             JOIN receipts r ON r.command_id = s.command_id
             WHERE s.command_id = ?1 AND r.kind IN ('queue_next', 'steer')",
            params![command_id.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            },
        )
        .optional()?;

    let Some((conversation_id, status, resolution)) = row else {
        return Err(OpError::not_found("no queued execution with that id"));
    };

    Ok((
        ConversationId(parse_uuid(&conversation_id)?),
        parse_status(&status)?,
        resolution,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_done_only_resolves_dispatch_unknown() {
        assert!(decide(ResolveAction::MarkDone, CommandStatus::Queued, None).is_err());
        assert!(decide(ResolveAction::MarkDone, CommandStatus::Failed, None).is_err());
        assert!(matches!(
            decide(
                ResolveAction::MarkDone,
                CommandStatus::DispatchUnknown,
                None
            ),
            Ok(Decision::Apply(CommandStatus::Completed))
        ));
    }

    #[test]
    fn cancel_is_idempotent_only_for_its_own_resolution() {
        assert!(matches!(
            decide(
                ResolveAction::Cancel,
                CommandStatus::Cancelled,
                Some("cancel")
            ),
            Ok(Decision::AlreadyDone)
        ));
        assert!(decide(ResolveAction::Cancel, CommandStatus::Running, None).is_err());
        assert!(decide(ResolveAction::MarkDone, CommandStatus::Completed, None).is_err());
    }
}
