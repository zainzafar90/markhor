use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::{CommandId, ConversationId, Revision, RunId, Seq};
use rusqlite::{Connection, params};

use crate::journal::read::journal_head;
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

pub struct NewEvent {
    pub conversation_id: ConversationId,
    pub run_id: Option<RunId>,
    pub command_id: Option<CommandId>,
    pub event: Event,
}

pub fn now(conn: &Connection) -> Result<String, OpError> {
    let at = conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| {
        row.get(0)
    })?;

    Ok(at)
}

pub fn next_seq(conn: &Connection) -> Result<Seq, OpError> {
    Ok(journal_head(conn)? + 1)
}

pub fn next_revision(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Revision, OpError> {
    let revision: i64 = conn.query_row(
        "SELECT revision FROM conversations WHERE conversation_id = ?1",
        [conversation_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(to_u64(revision)? + 1)
}

/* journals one event; never commits */
pub fn append(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    new: NewEvent,
) -> Result<EventEnvelope, OpError> {
    let conversation_id = new.conversation_id;
    let envelope = insert_envelope(
        conn,
        meta,
        at,
        Some(conversation_id),
        new.run_id,
        new.command_id,
        new.event,
    )?;
    let touched = conn.execute(
        "UPDATE conversations SET revision = revision + 1, last_activity_at = ?2
         WHERE conversation_id = ?1",
        params![conversation_id.to_string(), at],
    )?;

    if touched != 1 {
        return Err(OpError::Persistence(format!(
            "conversation {conversation_id} missing while journaling"
        )));
    }

    Ok(envelope)
}

/* chat marks; activity and revision stay put */
pub fn append_quiet(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    conversation_id: ConversationId,
    event: Event,
) -> Result<EventEnvelope, OpError> {
    insert_envelope(conn, meta, at, Some(conversation_id), None, None, event)
}

/* a tool call during a run; activity and revision stay put */
pub fn append_run_quiet(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    conversation_id: ConversationId,
    run_id: RunId,
    event: Event,
) -> Result<EventEnvelope, OpError> {
    insert_envelope(
        conn,
        meta,
        at,
        Some(conversation_id),
        Some(run_id),
        None,
        event,
    )
}

/* project.* events; no conversation revision moves */
pub fn append_project(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    event: Event,
) -> Result<EventEnvelope, OpError> {
    insert_envelope(conn, meta, at, None, None, None, event)
}

fn insert_envelope(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    conversation_id: Option<ConversationId>,
    run_id: Option<RunId>,
    command_id: Option<CommandId>,
    event: Event,
) -> Result<EventEnvelope, OpError> {
    let envelope = EventEnvelope {
        environment_id: meta.environment_id,
        journal_generation: meta.journal_generation,
        seq: next_seq(conn)?,
        conversation_id,
        run_id,
        command_id,
        at: at.to_owned(),
        event,
    };
    let value = serde_json::to_value(&envelope)?;
    let event_type = value["type"]
        .as_str()
        .ok_or_else(|| OpError::Persistence("event encoded without a type".to_owned()))?
        .to_owned();

    conn.execute(
        "INSERT INTO journal (seq, generation, conversation_id, run_id, command_id, type, envelope)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            to_i64(envelope.seq)?,
            to_i64(envelope.journal_generation)?,
            conversation_id.map(|id| id.to_string()),
            run_id.map(|id| id.to_string()),
            command_id.map(|id| id.to_string()),
            event_type,
            value.to_string(),
        ],
    )?;

    Ok(envelope)
}

pub fn to_u64(value: i64) -> Result<u64, OpError> {
    u64::try_from(value).map_err(|_| OpError::Persistence(format!("negative stored count {value}")))
}

pub fn to_i64(value: u64) -> Result<i64, OpError> {
    i64::try_from(value).map_err(|_| OpError::Persistence(format!("count {value} overflows")))
}
