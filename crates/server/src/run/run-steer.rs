use rusqlite::{Connection, params};
use zenro_contract::block::user_block_id;
use zenro_contract::command::CommandStatus;
use zenro_contract::event::Event;
use zenro_contract::ids::{CommandId, ConversationId, RunId};

use crate::command::receipt::parse_uuid;
use crate::command::status::set_status;
use crate::history::block_write::move_block_to_end;
use crate::journal::append::{NewEvent, append, to_i64, to_u64};
use crate::op_error::OpError;
use crate::queue::reorder::{apply_moves, planned_moves, queued_places};
use crate::run::record::{RunOutcome, RunScope};

/* conditional: only a waiting steer for this run */
pub fn mark_delivered(conn: &Connection, command_id: CommandId) -> Result<bool, OpError> {
    let changed = conn.execute(
        "UPDATE command_states SET status = 'delivered'
         WHERE command_id = ?1 AND status = 'steering'",
        params![command_id.to_string()],
    )?;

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

/* B6: the row moves to where the agent took it */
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

/* B8: never lost; next turn, in order sent */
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
        RunOutcome::Unknown { .. } => mark_unknown_steers(conn, scope, &missed, at),
        RunOutcome::Ended { .. } => requeue_steers(conn, scope, &missed, at),
    }
}

fn requeue_steers(
    conn: &Connection,
    scope: &RunScope,
    missed: &[CommandId],
    at: &str,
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
            },
        )?;
    }

    let places = queued_places(conn, scope.conversation_id)?;
    let rest = places
        .iter()
        .map(|place| place.command_id)
        .filter(|id| !missed.contains(id));
    let order: Vec<CommandId> = missed.iter().copied().chain(rest).collect();
    let moves = planned_moves(&places, &order);

    if moves.is_empty() {
        return Ok(());
    }

    apply_moves(conn, &moves)?;
    journal(conn, scope, None, at, Event::QueueReordered { moves })
}

fn mark_unknown_steers(
    conn: &Connection,
    scope: &RunScope,
    missed: &[CommandId],
    at: &str,
) -> Result<(), OpError> {
    for command_id in missed {
        set_status(conn, *command_id, CommandStatus::DispatchUnknown)?;

        /* no run_id; a steer owns no run */
        let event = NewEvent {
            conversation_id: scope.conversation_id,
            run_id: None,
            command_id: Some(*command_id),
            event: Event::RunDispatchUnknown {
                reason: "steer delivery was not confirmed before the run became unknown".to_owned(),
            },
        };

        append(conn, scope.meta, at, event)?;
    }

    Ok(())
}

fn waiting_steers(conn: &Connection, run_id: RunId) -> Result<Vec<CommandId>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT q.command_id FROM command_states q JOIN receipts r ON r.command_id = q.command_id
         WHERE q.status = 'steering' AND r.expected_run_id = ?1 ORDER BY r.seq",
    )?;
    let rows = statement.query_map(params![run_id.to_string()], |row| row.get::<_, String>(0))?;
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
