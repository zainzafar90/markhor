use rusqlite::{Connection, OptionalExtension, Transaction, params};
use zenro_contract::adapter::SteerInput;
use zenro_contract::block::user_block_id;
use zenro_contract::command::{CommandKind, CommandStatus, SubmitCommand};
use zenro_contract::event::Event;
use zenro_contract::ids::{CommandId, RunId};
use zenro_contract::queue_edit::SteerQueued;
use zenro_contract::reply::ErrorCode;
use zenro_contract::write::OkReply;

use crate::adapter_select::Adapters;
use crate::command::decline::decline_pending;
use crate::command::receipt::parse_uuid;
use crate::command::steer::steerable_run;
use crate::command::submit::SubmitContext;
use crate::command::target::{load_conversation, validate_harness, validate_shape};
use crate::command::text::text_command;
use crate::command::wake::{Wake, wake};
use crate::history::block_write::move_block_to_end;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::queue::edit::{QueuedCommand, apply_edit, load_queued, require_queued};
use crate::store::open::EnvironmentMeta;

/* Send now: one write, or nothing changes */
pub async fn steer_queued(
    ctx: &SubmitContext,
    command_id: CommandId,
    body: SteerQueued,
) -> Result<OkReply, OpError> {
    let meta = ctx.store.meta();
    let adapters = ctx.adapters.clone();
    let active_runs = ctx.active_runs.clone();
    let scheduler = ctx.scheduler.clone();

    ctx.store
        .write_then(
            move |tx| promote(tx, meta, &adapters, command_id, &body),
            move |woken: &Wake| wake(woken, &scheduler, &active_runs),
        )
        .await?;

    Ok(OkReply {
        environment_id: meta.environment_id,
    })
}

fn promote(
    tx: &Transaction<'_>,
    meta: EnvironmentMeta,
    adapters: &Adapters,
    command_id: CommandId,
    body: &SteerQueued,
) -> Result<Wake, OpError> {
    if body
        .expected_environment_id
        .is_some_and(|expected| expected != meta.environment_id)
    {
        return Err(OpError::rejected(
            ErrorCode::EnvironmentMismatch,
            "command was meant for a different environment",
        ));
    }

    let queued = load_queued(tx, command_id)?;

    if already_steering(tx, &queued, command_id, body.expected_run_id)? {
        return same_body_replay(&queued, body);
    }

    require_queued(&queued)?;
    validate_row(tx, adapters, &queued, command_id, body)?;

    let run_id = steerable_run(tx, queued.conversation_id, Some(body.expected_run_id))?;
    let at = now(tx)?;

    if body.text != queued.text {
        apply_edit(tx, command_id, &body.text)?;
        journal(tx, meta, &at, &queued, (None, command_id), edited(body))?;
    }

    let declined = decline_pending(tx, meta, &at, run_id)?;
    let changed = tx.execute(
        "UPDATE command_states SET status = 'steering', steer_run_id = ?2
         WHERE command_id = ?1 AND status = 'queued'",
        params![command_id.to_string(), run_id.to_string()],
    )?;

    if changed != 1 {
        return Err(OpError::invalid(
            "only a queued message can change; this one already started",
        ));
    }

    move_block_to_end(tx, queued.conversation_id, &user_block_id(command_id))?;
    journal(
        tx,
        meta,
        &at,
        &queued,
        (Some(run_id), command_id),
        Event::CommandPromoted {},
    )?;

    let steer = SteerInput {
        command_id,
        text: body.text.clone(),
    };

    Ok(Wake::Steer(run_id, declined, steer))
}

/* another tab's different text must not read as success */
fn same_body_replay(queued: &QueuedCommand, body: &SteerQueued) -> Result<Wake, OpError> {
    if queued.text != body.text {
        return Err(OpError::rejected(
            ErrorCode::CommandIdConflict,
            "this message was already sent now with different text",
        ));
    }

    Ok(Wake::Nothing)
}

/* a replay for the same run changes nothing */
fn already_steering(
    conn: &Connection,
    queued: &QueuedCommand,
    command_id: CommandId,
    expected: RunId,
) -> Result<bool, OpError> {
    if !matches!(
        queued.status,
        CommandStatus::Steering | CommandStatus::Delivered
    ) {
        return Ok(false);
    }

    let steer_run: Option<String> = conn
        .query_row(
            "SELECT steer_run_id FROM command_states WHERE command_id = ?1",
            params![command_id.to_string()],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    let steer_run = steer_run.map(|id| parse_uuid(&id).map(RunId)).transpose()?;

    Ok(steer_run == Some(expected))
}

/* the same rules as a steer sent from the composer */
fn validate_row(
    conn: &Connection,
    adapters: &Adapters,
    queued: &QueuedCommand,
    command_id: CommandId,
    body: &SteerQueued,
) -> Result<(), OpError> {
    let attached: bool = conn.query_row(
        "SELECT attachments IS NOT NULL FROM blocks WHERE block_id = ?1",
        params![user_block_id(command_id).0],
        |row| row.get(0),
    )?;

    if attached {
        return Err(OpError::invalid(
            "steer is text only; send attachments as a new message",
        ));
    }

    let steer = SubmitCommand {
        expected_run_id: Some(body.expected_run_id),
        expected_environment_id: body.expected_environment_id,
        ..text_command(command_id, CommandKind::Steer, body.text.clone())
    };

    validate_shape(&steer)?;

    let conversation = load_conversation(conn, queued.conversation_id)?;

    validate_harness(adapters, conversation.harness, &steer)
}

fn edited(body: &SteerQueued) -> Event {
    Event::CommandEdited {
        text: body.text.clone(),
    }
}

fn journal(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    queued: &QueuedCommand,
    (run_id, command_id): (Option<RunId>, CommandId),
    event: Event,
) -> Result<(), OpError> {
    let new = NewEvent {
        conversation_id: queued.conversation_id,
        run_id,
        command_id: Some(command_id),
        event,
    };

    append(conn, meta, at, new).map(|_| ())
}
