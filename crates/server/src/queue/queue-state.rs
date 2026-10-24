use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::block::user_block_id;
use zenro_contract::command::SubmitCommand;
use zenro_contract::event::{Event, EventEnvelope};
use zenro_contract::ids::ConversationId;

use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::{NewEvent, append};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

pub const USER_RESUMED: &str = "user resumed";
pub const COMMAND_RESOLVED: &str = "command resolved";

/* None means the queue is active */
pub fn paused_reason(conn: &Connection, id: ConversationId) -> Result<Option<String>, OpError> {
    let reason: Option<Option<String>> = conn
        .query_row(
            "SELECT queue_paused_reason FROM conversations WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    match reason {
        Some(reason) => Ok(reason),
        None => Err(OpError::not_found("conversation not found")),
    }
}

pub fn pause_queue(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    conversation_id: ConversationId,
    reason: &str,
) -> Result<Option<EventEnvelope>, OpError> {
    if paused_reason(conn, conversation_id)?.is_some() {
        return Ok(None);
    }

    set_reason(conn, conversation_id, Some(reason))?;

    let event = Event::QueuePaused {
        reason: reason.to_owned(),
    };

    append(conn, meta, at, queue_event(conversation_id, event)).map(Some)
}

pub fn resume_queue(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    conversation_id: ConversationId,
    reason: &str,
) -> Result<Option<EventEnvelope>, OpError> {
    if paused_reason(conn, conversation_id)?.is_none() {
        return Ok(None);
    }

    set_reason(conn, conversation_id, None)?;

    let event = Event::QueueResumed {
        reason: reason.to_owned(),
    };

    append(conn, meta, at, queue_event(conversation_id, event)).map(Some)
}

fn set_reason(conn: &Connection, id: ConversationId, reason: Option<&str>) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET queue_paused_reason = ?2 WHERE conversation_id = ?1",
        params![id.to_string(), reason],
    )?;

    Ok(())
}

fn queue_event(conversation_id: ConversationId, event: Event) -> NewEvent {
    NewEvent {
        conversation_id,
        run_id: None,
        command_id: None,
        event,
    }
}

pub fn enqueue_command(
    tx: &Connection,
    conversation_id: ConversationId,
    body: &SubmitCommand,
) -> Result<(), OpError> {
    tx.execute(
        "UPDATE conversations SET next_queue_position = next_queue_position + 1
         WHERE conversation_id = ?1",
        params![conversation_id.to_string()],
    )?;

    let row = BlockRow {
        block_id: user_block_id(body.command_id).0,
        command_id: Some(body.command_id),
        kind: "user_text",
        text: Some(body.text.clone()),
        ..BlockRow::default()
    };

    insert_block(tx, conversation_id, row)
}
