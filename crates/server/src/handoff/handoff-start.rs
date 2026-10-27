use rusqlite::{Connection, params};
use zenro_contract::ids::{CommandId, ConversationId, NativeSessionId, RunId};

use crate::handoff::sessions::{record_seen, record_started};
use crate::op_error::OpError;

/* the agent reported its session: it is the chat's, but holds nothing yet */
pub fn on_run_started(
    conn: &Connection,
    chat: ConversationId,
    session: &NativeSessionId,
) -> Result<(), OpError> {
    abandon_cut_owner(conn, chat)?;

    record_started(conn, chat, session)
}

/* an unspent cut left the old agent's session holding rewound turns */
/* an unspent cut leaves the old session unusable */
fn abandon_cut_owner(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE chat_sessions SET stale = 1
         WHERE conversation_id = ?1
           AND (harness, acp_agent, account_id) = (
               SELECT json_extract(pending_switch, '$.from.harness'),
                      COALESCE(json_extract(pending_switch, '$.from.acp_agent'), ''),
                      COALESCE(json_extract(pending_switch, '$.from.account'), '')
               FROM conversations
               WHERE conversation_id = ?1 AND cut IS NOT NULL AND pending_switch IS NOT NULL)",
        params![chat.to_string()],
    )?;

    Ok(())
}

/* the agent answered, so it received the prompt and any brief with it */
pub fn run_delivered(conn: &Connection, run: RunId, command: CommandId) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM command_states WHERE command_id = ?2 AND status = 'completed')
            OR EXISTS (SELECT 1 FROM blocks WHERE run_id = ?1 AND kind IN
                ('assistant_text', 'reasoning', 'tool', 'approval', 'question'))",
        params![run.to_string(), command.to_string()],
        |row| row.get(0),
    )?)
}

/* a delivered run: the agent has seen every turn so far, and the pick is spent */
pub fn on_run_settled(
    conn: &Connection,
    chat: ConversationId,
    delivered: bool,
) -> Result<(), OpError> {
    if !delivered {
        return Ok(());
    }

    record_seen(conn, chat)?;
    conn.execute(
        "UPDATE conversations SET pending_switch = NULL WHERE conversation_id = ?1",
        params![chat.to_string()],
    )?;

    Ok(())
}
