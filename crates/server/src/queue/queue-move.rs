use markhor_contract::block::user_block_id;
use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::queue_edit::{MoveCommand, QueueMove};
use markhor_contract::write::OkReply;
use rusqlite::{Connection, params};

use crate::command::receipt::parse_uuid;
use crate::journal::append::{NewEvent, append, now, to_i64, to_u64};
use crate::op_error::OpError;
use crate::queue::edit::{load_queued, require_queued};
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;

/* one queued message: its turn and its row */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub command_id: CommandId,
    pub queue_position: u64,
    pub ordinal: u64,
}

/* None: the target is not in the queue */
pub fn reordered(
    queue: &[CommandId],
    moved: CommandId,
    before: Option<CommandId>,
) -> Option<Vec<CommandId>> {
    let mut order: Vec<CommandId> = queue.iter().copied().filter(|id| *id != moved).collect();

    let at = match before {
        None => order.len(),
        Some(target) if target == moved => queue.iter().position(|id| *id == moved)?,
        Some(target) => order.iter().position(|id| *id == target)?,
    };

    order.insert(at, moved);

    Some(order)
}

/* the old slots, handed out in the new order */
pub fn planned_moves(places: &[Place], order: &[CommandId]) -> Vec<QueueMove> {
    let mut positions: Vec<u64> = places.iter().map(|place| place.queue_position).collect();
    let mut ordinals: Vec<u64> = places.iter().map(|place| place.ordinal).collect();

    positions.sort_unstable();
    ordinals.sort_unstable();

    order
        .iter()
        .zip(positions.into_iter().zip(ordinals))
        .filter(|(id, (position, ordinal))| {
            !places.iter().any(|place| {
                place.command_id == **id
                    && place.queue_position == *position
                    && place.ordinal == *ordinal
            })
        })
        .map(|(id, (queue_position, ordinal))| QueueMove {
            command_id: *id,
            queue_position,
            ordinal,
        })
        .collect()
}

pub fn queued_places(
    conn: &Connection,
    conversation: ConversationId,
) -> Result<Vec<Place>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT q.command_id, q.queue_position, b.ordinal FROM command_states q
         JOIN blocks b ON b.block_id = 'cmd:' || q.command_id
         WHERE q.conversation_id = ?1 AND q.status = 'queued' ORDER BY q.queue_position",
    )?;
    let rows = statement.query_map(params![conversation.to_string()], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    let mut places = Vec::new();

    for row in rows {
        let (id, position, ordinal) = row?;

        places.push(Place {
            command_id: CommandId(parse_uuid(&id)?),
            queue_position: to_u64(position)?,
            ordinal: to_u64(ordinal)?,
        });
    }

    Ok(places)
}

/* negate first: block ordinals are a primary key */
pub fn apply_moves(conn: &Connection, moves: &[QueueMove]) -> Result<(), OpError> {
    for each in moves {
        let block = user_block_id(each.command_id).0;

        conn.execute(
            "UPDATE blocks SET ordinal = -?2 WHERE block_id = ?1",
            params![block, to_i64(each.ordinal)?],
        )?;
        conn.execute(
            "UPDATE command_states SET queue_position = ?2 WHERE command_id = ?1",
            params![each.command_id.to_string(), to_i64(each.queue_position)?],
        )?;
    }

    for each in moves {
        conn.execute(
            "UPDATE blocks SET ordinal = -ordinal WHERE block_id = ?1",
            params![user_block_id(each.command_id).0],
        )?;
    }

    Ok(())
}

/* idempotent: the same target twice moves once */
pub async fn move_command(
    store: &Store,
    command_id: CommandId,
    body: MoveCommand,
) -> Result<OkReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            let command = load_queued(tx, command_id)?;

            refuse_if_leaving(tx, command.conversation_id)?;
            require_queued(&command)?;

            let places = queued_places(tx, command.conversation_id)?;
            let queue: Vec<CommandId> = places.iter().map(|place| place.command_id).collect();
            let order = reordered(&queue, command_id, body.before)
                .ok_or_else(|| OpError::invalid("move target is not a queued message here"))?;
            let moves = planned_moves(&places, &order);

            if moves.is_empty() {
                return Ok(());
            }

            apply_moves(tx, &moves)?;

            let event = NewEvent {
                conversation_id: command.conversation_id,
                run_id: None,
                command_id: Some(command_id),
                event: Event::QueueReordered { moves },
            };

            append(tx, meta, &now(tx)?, event)?;

            Ok(())
        })
        .await?;

    Ok(OkReply {
        environment_id: meta.environment_id,
    })
}

#[cfg(test)]
#[path = "queue-move-tests.rs"]
mod tests;
