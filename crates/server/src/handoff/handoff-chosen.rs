use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::handoff::pending::{decode, encode};
use crate::op_error::OpError;

type Row = (String, String, Option<String>);

/* run before the new values are saved, so the pick's own echo changes nothing */
pub fn note_chosen(
    conn: &Connection,
    chat: ConversationId,
    mode: PermissionMode,
    plan: PlanMode,
) -> Result<(), OpError> {
    let row: Option<Row> = conn
        .query_row(
            "SELECT permission_mode, plan, pending_switch FROM conversations
             WHERE conversation_id = ?1",
            params![chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((current_mode, current_plan, raw)) = row else {
        return Ok(());
    };
    let Some(mut pending) = decode(raw.as_deref())? else {
        return Ok(());
    };
    let (mode_changed, plan_changed) =
        (mode.as_str() != current_mode, plan.as_str() != current_plan);

    if !mode_changed && !plan_changed {
        return Ok(());
    }

    if mode_changed {
        pending.chosen_mode = Some(mode);
    }

    if plan_changed {
        pending.chosen_plan = Some(plan);
    }

    conn.execute(
        "UPDATE conversations SET pending_switch = ?2 WHERE conversation_id = ?1",
        params![chat.to_string(), encode(Some(&pending))?],
    )?;

    Ok(())
}
