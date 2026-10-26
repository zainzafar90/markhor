use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::{ConversationId, EnvironmentId, TransferId};
use zenro_contract::transfer::{Machine, TransferState, TransferView};

use crate::command::receipt::parse_uuid;
use crate::journal::append::now;
use crate::op_error::OpError;

/* the hub's durable record of one move */
#[derive(Debug, Clone)]
pub struct Transfer {
    pub transfer_id: TransferId,
    pub conversation_id: ConversationId,
    pub target_conversation_id: ConversationId,
    pub source: Machine,
    pub target: Machine,
    pub state: TransferState,
    pub reason: Option<String>,
    /* the target may hold a staged copy; cancel must clear it first */
    pub target_touched: bool,
    /* the source may hold the lock; undoing must unlock it */
    pub lock_sent: bool,
    /* the move is being undone; the source stays locked until it is */
    pub releasing: bool,
    pub updated_at: String,
}

const COLUMNS: &str = "transfer_id, conversation_id, target_conversation_id, source, target, state,
    reason, target_touched, lock_sent, releasing, updated_at";

fn parse_state(text: &str) -> Result<TransferState, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown transfer state {text}")))
}

type Raw = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    bool,
    bool,
    bool,
    String,
);

fn parse(raw: Raw) -> Result<Transfer, OpError> {
    let (id, chat, target_chat, source, target, state, reason, touched, lock_sent, releasing, updated_at) = raw;

    Ok(Transfer {
        transfer_id: TransferId(parse_uuid(&id)?),
        conversation_id: ConversationId(parse_uuid(&chat)?),
        target_conversation_id: ConversationId(parse_uuid(&target_chat)?),
        source: serde_json::from_str(&source)?,
        target: serde_json::from_str(&target)?,
        state: parse_state(&state)?,
        reason,
        target_touched: touched,
        lock_sent,
        releasing,
        updated_at,
    })
}

pub fn find_transfer(conn: &Connection, id: TransferId) -> Result<Option<Transfer>, OpError> {
    let raw = conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM transfers WHERE transfer_id = ?1"),
            params![id.to_string()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                    row.get(8)?,
                    row.get(9)?,
                    row.get(10)?,
                ))
            },
        )
        .optional()?;

    raw.map(parse).transpose()
}

/* moves that did not settle, for the start-up check */
pub fn open_transfers(conn: &Connection) -> Result<Vec<Transfer>, OpError> {
    let mut statement = conn.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM transfers WHERE state NOT IN ('committed', 'failed')
         ORDER BY created_at"
    ))?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
            row.get(5)?,
            row.get(6)?,
            row.get(7)?,
            row.get(8)?,
            row.get(9)?,
            row.get(10)?,
        ))
    })?;

    rows.map(|raw| parse(raw?)).collect()
}

pub fn insert_transfer(conn: &Connection, transfer: &Transfer) -> Result<(), OpError> {
    let at = now(conn)?;

    conn.execute(
        "INSERT INTO transfers (transfer_id, conversation_id, target_conversation_id, source,
             target, state, reason, target_touched, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'preflight', NULL, 0, ?6, ?6)",
        params![
            transfer.transfer_id.to_string(),
            transfer.conversation_id.to_string(),
            transfer.target_conversation_id.to_string(),
            serde_json::to_string(&transfer.source)?,
            serde_json::to_string(&transfer.target)?,
            at
        ],
    )?;

    Ok(())
}

/* a settled move never changes again */
pub fn set_transfer_state(
    conn: &Connection,
    id: TransferId,
    state: TransferState,
    reason: Option<&str>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET state = ?2, reason = ?3, releasing = ?4, updated_at = ?5
         WHERE transfer_id = ?1 AND state NOT IN ('committed', 'failed')",
        params![
            id.to_string(),
            state.as_str(),
            reason,
            state == TransferState::Unknown && releasing(conn, id)?,
            now(conn)?
        ],
    )?;

    Ok(())
}

fn releasing(conn: &Connection, id: TransferId) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT releasing FROM transfers WHERE transfer_id = ?1",
        params![id.to_string()],
        |row| row.get(0),
    )?)
}

/* decided to undo: unknown until the target and the source confirm */
pub fn begin_release(conn: &Connection, id: TransferId, reason: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET state = 'unknown', reason = ?2, releasing = 1, updated_at = ?3
         WHERE transfer_id = ?1 AND state NOT IN ('committed', 'failed')",
        params![id.to_string(), reason, now(conn)?],
    )?;

    Ok(())
}

pub fn touch_target(conn: &Connection, id: TransferId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET target_touched = 1 WHERE transfer_id = ?1",
        params![id.to_string()],
    )?;

    Ok(())
}

pub fn touch_lock(conn: &Connection, id: TransferId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET lock_sent = 1 WHERE transfer_id = ?1",
        params![id.to_string()],
    )?;

    Ok(())
}

pub fn view_of(env: EnvironmentId, transfer: Transfer, replayed: bool) -> TransferView {
    TransferView {
        environment_id: env,
        transfer_id: transfer.transfer_id,
        conversation_id: transfer.conversation_id,
        target_conversation_id: transfer.target_conversation_id,
        source: transfer.source,
        target: transfer.target,
        state: transfer.state,
        reason: transfer.reason,
        replayed,
        updated_at: transfer.updated_at,
    }
}
