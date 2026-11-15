use markhor_contract::harness::Harness;
use markhor_contract::idle_compaction::{IdleCompaction, IdleFacts, idle_compaction_tokens};
use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::{Connection, params};

use crate::op_error::OpError;

pub fn read_idle_mode(conn: &Connection) -> Result<IdleCompaction, OpError> {
    let text: String = conn.query_row(
        "SELECT idle_compaction FROM server_settings WHERE singleton = 1",
        [],
        |row| row.get(0),
    )?;

    IdleCompaction::parse(&text)
        .ok_or_else(|| OpError::Persistence(format!("unknown idle compaction mode {text}")))
}

pub fn write_idle_mode(conn: &Connection, mode: IdleCompaction) -> Result<(), OpError> {
    conn.execute(
        "UPDATE server_settings SET idle_compaction = ?1 WHERE singleton = 1",
        params![mode.as_str()],
    )?;

    Ok(())
}

/* the tokens to compact before this send, or none */
pub fn idle_compaction_for(
    conn: &Connection,
    conversation_id: ConversationId,
    command_id: CommandId,
    harness: Harness,
    text: &str,
    now_ms: i64,
) -> Result<Option<u64>, OpError> {
    let (last_secs, tokens, skipped): (Option<i64>, Option<i64>, bool) = conn.query_row(
        "SELECT CAST(strftime('%s', c.last_model_at) AS INTEGER), c.context_tokens,
                COALESCE((SELECT r.skip_idle_compaction FROM receipts r
                          WHERE r.command_id = ?2), 0)
         FROM conversations c WHERE c.conversation_id = ?1",
        params![conversation_id.to_string(), command_id.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;

    Ok(idle_compaction_tokens(&IdleFacts {
        mode: read_idle_mode(conn)?,
        harness,
        text,
        skipped,
        last_model_at_ms: last_secs.map(|secs| secs * 1_000),
        context_tokens: tokens.and_then(|tokens| u64::try_from(tokens).ok()),
        now_ms,
    }))
}
