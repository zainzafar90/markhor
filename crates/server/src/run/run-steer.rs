use markhor_contract::block::user_block_id;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use rusqlite::{Connection, params};

use crate::command::receipt::parse_uuid;
use crate::history::block_write::move_block_to_end;
use crate::journal::append::{NewEvent, append, to_i64, to_u64};
use crate::op_error::OpError;
use crate::queue::reorder::{apply_moves, planned_moves, queued_places};
use crate::run::record::{RunOutcome, RunScope};
use crate::run::steer_unknown::{UNCONFIRMED, mark_unknown_steers};
use crate::schedule::settle::on_command_status;

/* conditional: only a waiting steer for this run */
pub fn mark_delivered(conn: &Connection, command_id: CommandId) -> Result<bool, OpError> {
    let changed = conn.execute(
        "UPDATE command_states SET status = 'delivered'
         WHERE command_id = ?1 AND status = 'steering'",
        params![command_id.to_string()],
    )?;

    if changed == 1 {
        on_command_status(conn, command_id, CommandStatus::Delivered)?;
    }

    Ok(changed == 1)
}

pub fn mark_requeued(
    conn: &Connection,
    command_id: CommandId,
    position: u64,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE command_states SET status = 'queued', queue_position = ?2 WHERE command_id = ?1",
        params![command_id.to_string(), to_i64(position)?],
    )?;

    Ok(())
}

/* row moves to where agent took it */
pub fn record_steer_delivered(
    conn: &Connection,
    scope: &RunScope,
    command_id: CommandId,
    at: &str,
) -> Result<(), OpError> {
    let ours = waiting_steers(conn, scope.run_id)?.contains(&command_id);

    if !ours || !mark_delivered(conn, command_id)? {
        tracing::warn!(run_id = %scope.run_id, %command_id, "delivery for no waiting steer ignored");

        return Ok(());
    }

    move_block_to_end(conn, scope.conversation_id, &user_block_id(command_id))?;
    journal(
        conn,
        scope,
        Some(command_id),
        at,
        Event::RunSteerDelivered {},
    )
}

/* never lost; next turn, in order sent */
pub fn settle_missed_steers(
    conn: &Connection,
    scope: &RunScope,
    at: &str,
    outcome: &RunOutcome,
) -> Result<(), OpError> {
    let missed = waiting_steers(conn, scope.run_id)?;

    if missed.is_empty() {
        return Ok(());
    }

    match outcome {
        RunOutcome::Unknown { .. } => mark_unknown_steers(conn, scope, &missed, at, UNCONFIRMED),
        RunOutcome::Ended { .. } => requeue_steers(conn, scope, &missed, at, None),
    }
}

pub fn requeue_steers(
    conn: &Connection,
    scope: &RunScope,
    missed: &[CommandId],
    at: &str,
    reason: Option<&str>,
) -> Result<(), OpError> {
    for command_id in missed {
        let position = take_position(conn, scope.conversation_id)?;

        mark_requeued(conn, *command_id, position)?;
        journal(
            conn,
            scope,
            Some(*command_id),
            at,
            Event::CommandRequeued {
                queue_position: position,
                reason: reason.map(str::to_owned),
            },
        )?;
    }

    let places = queued_places(conn, scope.conversation_id)?;
    let earlier: Vec<CommandId> = queued_steers(conn, scope.conversation_id)?
        .into_iter()
        .filter(|id| !missed.contains(id))
        .collect();
    let rest = places
        .iter()
        .map(|place| place.command_id)
        .filter(|id| !missed.contains(id) && !earlier.contains(id));
    let order: Vec<CommandId> = earlier.iter().chain(missed).copied().chain(rest).collect();
    let moves = planned_moves(&places, &order);

    if moves.is_empty() {
        return Ok(());
    }

    apply_moves(conn, &moves)?;
    journal(conn, scope, None, at, Event::QueueReordered { moves })
}

pub fn waiting_steers(conn: &Connection, run_id: RunId) -> Result<Vec<CommandId>, OpError> {
    let mut statement = conn.prepare_cached(
        /* promotion moves block last: order is steer order */
        "SELECT q.command_id FROM command_states q JOIN receipts r ON r.command_id = q.command_id
         LEFT JOIN blocks b ON b.block_id = 'cmd:' || q.command_id
         WHERE q.status = 'steering' AND COALESCE(q.steer_run_id, r.expected_run_id) = ?1
         ORDER BY b.ordinal, r.seq",
    )?;
    let rows = statement.query_map(params![run_id.to_string()], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();

    for row in rows {
        ids.push(CommandId(parse_uuid(&row?)?));
    }

    Ok(ids)
}

/* already requeued steers keep their place */
fn queued_steers(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Vec<CommandId>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT q.command_id FROM command_states q JOIN receipts r ON r.command_id = q.command_id
         WHERE q.conversation_id = ?1 AND q.status = 'queued'
           AND (q.steer_run_id IS NOT NULL OR r.kind = 'steer')
         ORDER BY q.queue_position",
    )?;
    let rows = statement.query_map(params![conversation_id.to_string()], |row| {
        row.get::<_, String>(0)
    })?;
    let mut ids = Vec::new();

    for row in rows {
        ids.push(CommandId(parse_uuid(&row?)?));
    }

    Ok(ids)
}

fn take_position(conn: &Connection, conversation_id: ConversationId) -> Result<u64, OpError> {
    let position: i64 = conn.query_row(
        "UPDATE conversations SET next_queue_position = next_queue_position + 1
         WHERE conversation_id = ?1 RETURNING next_queue_position - 1",
        params![conversation_id.to_string()],
        |row| row.get(0),
    )?;

    to_u64(position)
}

fn journal(
    conn: &Connection,
    scope: &RunScope,
    command_id: Option<CommandId>,
    at: &str,
    event: Event,
) -> Result<(), OpError> {
    let new = NewEvent {
        conversation_id: scope.conversation_id,
        run_id: Some(scope.run_id),
        command_id,
        event,
    };

    append(conn, scope.meta, at, new).map(|_| ())
}
