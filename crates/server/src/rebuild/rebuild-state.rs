use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::command::{CommandStatus, Receipt};
use markhor_contract::event::{ApprovalStatus, TitleSource};
use markhor_contract::ids::{ApprovalId, ConversationId};
use rusqlite::{Connection, params};

use crate::approval::status::status_text as approval_text;
use crate::command::status::status_text;
use crate::conversation::title::title_source_text;
use crate::journal::append::to_i64;
use crate::op_error::OpError;
use crate::rebuild::blocks::EventRow;
use crate::rebuild::conversation_column::ConversationColumn;

/* as append does for every event */
pub fn touch_conversation(conn: &Connection, id: ConversationId, at: &str) -> Result<(), OpError> {
    let touched = conn.execute(
        "UPDATE conversations SET revision = revision + 1, last_activity_at = ?2
         WHERE conversation_id = ?1",
        params![id.to_string(), at],
    )?;

    if touched != 1 {
        return Err(OpError::Persistence(format!(
            "journal names conversation {id}, which has no row"
        )));
    }

    Ok(())
}

pub fn set_conversation(
    conn: &Connection,
    id: ConversationId,
    column: ConversationColumn,
    value: Option<&str>,
) -> Result<(), OpError> {
    let sql = format!(
        "UPDATE conversations SET {} WHERE conversation_id = ?1",
        column.assignment()
    );

    match value {
        Some(value) => conn.execute(&sql, params![id.to_string(), value])?,
        None => conn.execute(&sql, params![id.to_string()])?,
    };

    Ok(())
}

pub fn set_title(
    conn: &Connection,
    id: ConversationId,
    title: &str,
    source: Option<TitleSource>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET title = ?2, title_source = ?3 WHERE conversation_id = ?1",
        params![id.to_string(), title, source.map(title_source_text)],
    )?;

    Ok(())
}

pub fn set_settings(
    conn: &Connection,
    id: ConversationId,
    subagents: Subagents,
    default_model: &str,
) -> Result<(), OpError> {
    set_conversation(
        conn,
        id,
        ConversationColumn::Subagents,
        Some(subagents.as_str()),
    )?;
    set_conversation(
        conn,
        id,
        ConversationColumn::DefaultModel,
        Some(default_model),
    )
}

/* created chats start in their agent's native mode */
pub fn set_native_controls(conn: &Connection, id: ConversationId) -> Result<(), OpError> {
    set_conversation(conn, id, ConversationColumn::NativeControls, None)
}

pub fn set_controls(
    conn: &Connection,
    id: ConversationId,
    mode: PermissionMode,
    plan: PlanMode,
    effort: &str,
) -> Result<(), OpError> {
    set_conversation(
        conn,
        id,
        ConversationColumn::PermissionMode,
        Some(mode.as_str()),
    )?;
    set_conversation(conn, id, ConversationColumn::Plan, Some(plan.as_str()))?;
    set_conversation(conn, id, ConversationColumn::Effort, Some(effort))
}

pub fn insert_command(
    conn: &Connection,
    receipt: &Receipt,
    status: CommandStatus,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO command_states (command_id, conversation_id, queue_position, status)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            receipt.command_id.to_string(),
            receipt.conversation_id.to_string(),
            to_i64(receipt.queue_position)?,
            status_text(status),
        ],
    )?;

    Ok(())
}

pub fn set_command(
    conn: &Connection,
    row: &EventRow,
    status: CommandStatus,
    resolution: Option<&str>,
) -> Result<(), OpError> {
    let command_id = row.command()?;
    let changed = conn.execute(
        "UPDATE command_states SET status = ?2, run_id = COALESCE(?3, run_id),
             resolution = COALESCE(?4, resolution)
         WHERE command_id = ?1",
        params![
            command_id.to_string(),
            status_text(status),
            row.run_id.map(|id| id.to_string()),
            resolution,
        ],
    )?;

    if changed != 1 {
        return Err(OpError::Persistence(format!(
            "event {} names command {command_id}, which was never accepted",
            row.seq
        )));
    }

    Ok(())
}

pub fn resolve_approval(
    conn: &Connection,
    row: &EventRow,
    approval_id: ApprovalId,
    status: ApprovalStatus,
) -> Result<(), OpError> {
    let updated = conn.execute(
        "UPDATE approvals SET status = ?2, resolved_at = ?3 WHERE approval_id = ?1",
        params![approval_id.to_string(), approval_text(status), row.at],
    )?;

    one_approval(approval_id, updated)
}

pub fn one_approval(approval_id: ApprovalId, updated: usize) -> Result<(), OpError> {
    if updated != 1 {
        return Err(OpError::Persistence(format!(
            "approval {approval_id} is journaled but has no stored row to keep its native id"
        )));
    }

    Ok(())
}

/* claimed runs with no journaled event yet */
pub fn apply_dispatches(conn: &Connection) -> Result<(), OpError> {
    conn.execute(
        "UPDATE command_states SET run_id = d.run_id,
             status = CASE command_states.status WHEN 'queued' THEN 'dispatching'
                      ELSE command_states.status END
         FROM run_dispatches d WHERE d.command_id = command_states.command_id",
        [],
    )?;

    Ok(())
}
