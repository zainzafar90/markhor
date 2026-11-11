use std::collections::HashSet;

use markhor_contract::conversation_marks::{MarksReply, MovePlace};
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::conversation::marks::read_marks;
use crate::conversation::marks_row::save_marks;
use crate::conversation::order_rule::{RunChat, plan_move};
use crate::journal::append::{append_quiet, now, to_u64};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;

pub const MAX_RUN: usize = 500;

fn read_run(
    tx: &Connection,
    run: &[ConversationId],
    moved: ConversationId,
) -> Result<Vec<RunChat>, OpError> {
    let mut home: Option<Option<String>> = None;
    let mut out = Vec::with_capacity(run.len());

    for id in run {
        let row: Option<(Option<String>, Option<i64>)> = tx
            .query_row(
                "SELECT project_id, sort_order FROM conversations WHERE conversation_id = ?1",
                params![id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((project, order)) = row else {
            return Err(OpError::not_found("conversation not found"));
        };

        if *home.get_or_insert_with(|| project.clone()) != project {
            return Err(OpError::invalid("chats are not in the same project"));
        }

        out.push((*id, order.map(to_u64).transpose()?));
    }

    if !run.contains(&moved) {
        return Err(OpError::invalid("moved chat is not in the run"));
    }

    Ok(out)
}

fn validate_run(
    run: &[ConversationId],
    moved: ConversationId,
    target: ConversationId,
) -> Result<(), OpError> {
    let unique: HashSet<_> = run.iter().collect();

    if moved == target {
        return Err(OpError::invalid("a chat cannot move beside itself"));
    }

    if run.len() > MAX_RUN || unique.len() != run.len() {
        return Err(OpError::invalid("run must be at most 500 distinct chats"));
    }

    Ok(())
}

/* one journal event per chat whose rank changed */
pub fn move_in(
    tx: &Connection,
    meta: EnvironmentMeta,
    moved: ConversationId,
    target: ConversationId,
    place: MovePlace,
    run: &[ConversationId],
) -> Result<MarksReply, OpError> {
    validate_run(run, moved, target)?;
    refuse_if_leaving(tx, moved)?;

    let at = now(tx)?;
    let planned = plan_move(&read_run(tx, run, moved)?, moved, target, place)?;

    for (id, rank) in &planned {
        let (mut marks, _) = read_marks(tx, *id)?;

        marks.order = Some(*rank);
        save_marks(tx, *id, &marks)?;
        append_quiet(tx, meta, &at, *id, Event::ConversationMarked(marks))?;
    }

    let (marks, _) = read_marks(tx, moved)?;

    Ok(MarksReply {
        environment_id: meta.environment_id,
        replayed: planned.is_empty(),
        conversation_id: moved,
        marks,
    })
}
