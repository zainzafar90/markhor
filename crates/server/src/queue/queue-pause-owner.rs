use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::{CommandId, ConversationId, Seq};
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::{now, to_i64};
use crate::op_error::OpError;
use crate::queue::state::{COMMAND_RESOLVED, paused_reason, resume_queue};
use crate::store::open::EnvironmentMeta;

/* the column moves with each run.ended */
pub fn set_last_run_end(
    conn: &Connection,
    conversation_id: ConversationId,
    seq: Seq,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET last_run_end_seq = ?2 WHERE conversation_id = ?1",
        params![conversation_id.to_string(), to_i64(seq)?],
    )?;

    Ok(())
}

fn last_run_end(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Option<(String, String)>, OpError> {
    Ok(conn
        .query_row(
            "SELECT j.command_id, json_extract(j.envelope, '$.data.status')
             FROM conversations c JOIN journal j ON j.seq = c.last_run_end_seq
             WHERE c.conversation_id = ?1",
            params![conversation_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

pub fn pause_is_run_end_of(
    conn: &Connection,
    conversation_id: ConversationId,
    command_id: CommandId,
) -> Result<bool, OpError> {
    let Some(reason) = paused_reason(conn, conversation_id)? else {
        return Ok(false);
    };
    let Some((last, status)) = last_run_end(conn, conversation_id)? else {
        return Ok(false);
    };

    Ok(last == command_id.to_string() && reason == format!("run {status}"))
}

/* None: pause is not this failure's */
pub fn resume_run_end_of(
    tx: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    command_id: CommandId,
) -> Result<Option<EventEnvelope>, OpError> {
    if !pause_is_run_end_of(tx, conversation_id, command_id)? {
        return Ok(None);
    }

    let at = now(tx)?;

    resume_queue(tx, meta, &at, conversation_id, COMMAND_RESOLVED)
}
