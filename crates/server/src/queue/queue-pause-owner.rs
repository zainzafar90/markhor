use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::queue::state::{COMMAND_RESOLVED, paused_reason, resume_queue};
use crate::store::open::EnvironmentMeta;

/* the conversation's newest run end: whose it was and how it ended; same terms as the index */
fn last_run_end(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Option<(String, String)>, OpError> {
    Ok(conn
        .query_row(
            "SELECT command_id, json_extract(envelope, '$.data.status') FROM journal
             WHERE conversation_id = ?1
               AND type IN ('run.ended', 'run.approval_requested', 'run.question_asked',
                   'run.dispatch_unknown')
               AND type = 'run.ended'
             ORDER BY seq DESC LIMIT 1",
            params![conversation_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

/* the pause blocking now is the one this command's run end wrote, and no run ended since */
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

/* None: the pause is not this failure's, so it stays */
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
