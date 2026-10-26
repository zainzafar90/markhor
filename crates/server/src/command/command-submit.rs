use std::sync::Arc;

use rusqlite::{Transaction, params};
use tokio::sync::Notify;
use zenro_contract::command::{
    CommandKind, CommandStatus, Receipt, SettingsSnapshot, SubmitCommand,
};
use zenro_contract::event::{AcceptedCommand, Event};
use zenro_contract::ids::ConversationId;
use zenro_contract::reply::{AcceptedReply, ErrorCode};

use crate::adapter_select::Adapters;
use crate::attachment::claim::claim_attachments;
use crate::command::decline::decline_pending;
use crate::command::receipt::{find_receipt, insert_receipt};
use crate::command::status::{command_status, status_text};
use crate::command::target::{load_conversation, validate_harness, validate_shape};
use crate::command::wake::{Placement, Wake, place_command, wake};
use crate::conversation::title::title_first_message;
use crate::dispatch::active_runs::ActiveRuns;
use crate::handoff::admit::admit_first_send;
use crate::journal::append::{NewEvent, append, next_revision, next_seq, now};
use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::queue::state::{enqueue_command, insert_user_block};
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;

pub struct SubmitContext {
    pub store: Store,
    pub adapters: Arc<Adapters>,
    pub scheduler: Arc<Notify>,
    pub active_runs: Arc<ActiveRuns>,
}

pub struct Accepted {
    pub reply: AcceptedReply,
    pub wake: Wake,
}

pub async fn submit_command(
    ctx: &SubmitContext,
    conversation_id: ConversationId,
    body: SubmitCommand,
) -> Result<AcceptedReply, OpError> {
    let meta = ctx.store.meta();
    let adapters = ctx.adapters.clone();
    let scheduler = ctx.scheduler.clone();
    let active_runs = ctx.active_runs.clone();

    let accepted = ctx
        .store
        .write_then(
            move |tx| accept(tx, meta, &adapters, conversation_id, &body),
            move |accepted: &Accepted| wake(&accepted.wake, &scheduler, &active_runs),
        )
        .await?;

    Ok(accepted.reply)
}

/* identity resolves before kind and shape checks */
pub fn accept(
    tx: &Transaction<'_>,
    meta: EnvironmentMeta,
    adapters: &Adapters,
    conversation_id: ConversationId,
    body: &SubmitCommand,
) -> Result<Accepted, OpError> {
    if let Some(expected) = body.expected_environment_id
        && expected != meta.environment_id
    {
        return Err(OpError::rejected(
            ErrorCode::EnvironmentMismatch,
            "command was meant for a different environment",
        ));
    }

    if let Some(receipt) = find_receipt(tx, body.command_id)? {
        if receipt.fingerprint != body.fingerprint(conversation_id) {
            return Err(OpError::rejected(
                ErrorCode::CommandIdConflict,
                "command_id was already used for a different command",
            ));
        }

        let status = command_status(tx, receipt.command_id)?;
        let reply = accepted_reply(meta, receipt, status, true);

        return Ok(Accepted {
            reply,
            wake: Wake::Nothing,
        });
    }

    validate_shape(body)?;

    let conversation = load_conversation(tx, conversation_id)?;

    refuse_if_leaving(tx, conversation_id)?;

    validate_harness(adapters, conversation.harness, body)?;

    if conversation.switching {
        admit_first_send(tx, conversation_id, body)?;
    }

    let Placement {
        queue_position: position,
        status,
        mut wake,
    } = place_command(tx, conversation_id, body, conversation.next_queue_position)?;
    let attachments = claim_attachments(tx, conversation_id, body)?;
    let at = now(tx)?;

    if let Wake::Steer(run_id, declined, _) = &mut wake {
        *declined = decline_pending(tx, meta, &at, *run_id)?;
    }

    let receipt = Receipt {
        command_id: body.command_id,
        conversation_id,
        kind: body.kind,
        fingerprint: body.fingerprint(conversation_id),
        queue_position: position,
        seq: next_seq(tx)?,
        revision: next_revision(tx, conversation_id)?,
        accepted_at: at.clone(),
        settings_snapshot: SettingsSnapshot {
            harness: conversation.harness,
            model: body
                .settings
                .model
                .clone()
                .unwrap_or(conversation.default_model),
            cwd: conversation.cwd,
        },
    };

    let event = NewEvent {
        conversation_id,
        run_id: None,
        command_id: Some(body.command_id),
        event: Event::CommandAccepted(AcceptedCommand {
            receipt: receipt.clone(),
            text: body.text.clone(),
            attachments: attachments.clone(),
        }),
    };
    let envelope = append(tx, meta, &at, event)?;

    if envelope.seq != receipt.seq {
        return Err(OpError::Persistence(
            "journal seq moved during accept".to_owned(),
        ));
    }

    insert_receipt(tx, &receipt, body)?;
    tx.execute(
        "INSERT INTO command_states (command_id, conversation_id, queue_position, status)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            body.command_id.to_string(),
            conversation_id.to_string(),
            i64::try_from(position).map_err(|_| OpError::invalid("queue is full"))?,
            status_text(status),
        ],
    )?;

    match body.kind {
        CommandKind::QueueNext => enqueue_command(tx, conversation_id, body, &attachments)?,
        CommandKind::Steer => {
            insert_user_block(tx, conversation_id, body.command_id, &body.text, &[])?
        }
        CommandKind::Interrupt => {}
    }

    title_first_message(tx, meta, &at, conversation_id, body, position)?;
    touch_project(tx, conversation_id, &at)?;

    Ok(Accepted {
        reply: accepted_reply(meta, receipt, status, false),
        wake,
    })
}

fn accepted_reply(
    meta: EnvironmentMeta,
    receipt: Receipt,
    status: CommandStatus,
    replayed: bool,
) -> AcceptedReply {
    AcceptedReply {
        environment_id: meta.environment_id,
        replayed,
        receipt,
        status,
    }
}
