use markhor_contract::conversation_marks::{MarksReply, MovePlace};
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::conversation::marks::read_marks;
use crate::conversation::marks_row::save_marks;
use crate::conversation::order_rule::{RunChat, plan_move};
use crate::journal::append::{append_quiet, now, to_u64};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;

fn project_of(tx: &Connection, id: ConversationId) -> Result<Option<String>, OpError> {
    tx.query_row(
        "SELECT project_id FROM conversations WHERE conversation_id = ?1",
        params![id.to_string()],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| OpError::not_found("conversation not found"))
}

/* live chats in server order */
fn read_scope(tx: &Connection, project: Option<&str>) -> Result<Vec<RunChat>, OpError> {
    let mut statement = tx.prepare_cached(
        "SELECT conversation_id, sort_order FROM conversations
         WHERE project_id IS ?1 AND archived_at IS NULL
         ORDER BY sort_order IS NULL, sort_order, last_activity_at DESC, conversation_id DESC",
    )?;
    let rows = statement.query_map(params![project], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?))
    })?;
    let mut out = Vec::new();

    for row in rows {
        let (id, order) = row?;
        let id = Uuid::parse_str(&id)
            .map_err(|_| OpError::invalid("stored conversation id is invalid"))?;

        out.push((ConversationId(id), order.map(to_u64).transpose()?));
    }

    Ok(out)
}

/* rebased on current order */
pub fn move_in(
    tx: &Connection,
    meta: EnvironmentMeta,
    moved: ConversationId,
    target: ConversationId,
    place: MovePlace,
) -> Result<MarksReply, OpError> {
    if moved == target {
        return Err(OpError::invalid("a chat cannot move beside itself"));
    }

    refuse_if_leaving(tx, moved)?;

    let project = project_of(tx, moved)?;

    if project_of(tx, target)? != project {
        return Err(OpError::invalid("chats are not in the same project"));
    }

    let at = now(tx)?;
    let planned = plan_move(&read_scope(tx, project.as_deref())?, moved, target, place)?;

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
