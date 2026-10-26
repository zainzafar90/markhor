use rusqlite::{Connection, params};
use zenro_contract::ids::{ConversationId, NativeSessionId};

use crate::handoff::sessions::{record_seen, record_started};
use crate::op_error::OpError;

/* the agent reported its session: it is the chat's, and the pick is spent */
pub fn on_run_started(
    conn: &Connection,
    chat: ConversationId,
    session: &NativeSessionId,
) -> Result<(), OpError> {
    abandon_cut_owner(conn, chat)?;
    record_started(conn, chat, session)?;
    conn.execute(
        "UPDATE conversations SET pending_switch = NULL WHERE conversation_id = ?1",
        params![chat.to_string()],
    )?;

    Ok(())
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

/* a finished run: the agent has seen every turn so far */
pub fn on_run_settled(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    record_seen(conn, chat)
}
