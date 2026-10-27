use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::{CommandId, ConversationId, NativeSessionId, RunId};

use crate::handoff::key::AgentKey;
use crate::handoff::sessions::{record_seen, record_seen_run, record_started};
use crate::handoff::state::read_agent;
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

/* the agent and sessions a run was sent to, from its dispatch record */
fn dispatched(conn: &Connection, run: RunId) -> Result<Option<(AgentKey, Vec<String>)>, OpError> {
    type Row = (
        String,
        Option<String>,
        Option<String>,
        String,
        Option<String>,
    );

    let row: Option<Row> = conn
        .query_row(
            "SELECT COALESCE(d.harness, r.harness), d.acp_agent, d.account_id, d.native_session_id,
                (SELECT json_extract(j.envelope, '$.data.native_session_id') FROM journal j
                 WHERE j.run_id = d.run_id AND j.type = 'run.started'
                 ORDER BY j.seq DESC LIMIT 1)
             FROM run_dispatches d JOIN receipts r ON r.command_id = d.command_id
             WHERE d.run_id = ?1",
            params![run.to_string()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()?;

    row.map(|(harness, acp, account, native, reported)| {
        let key = AgentKey::from_columns(&harness, acp, account)?;

        Ok((key, std::iter::once(native).chain(reported).collect()))
    })
    .transpose()
}

/* a delivered run: its own agent has seen its turns; the chat's pick is spent only if it is the chat's */
pub fn on_run_settled(
    conn: &Connection,
    chat: ConversationId,
    run: RunId,
    delivered: bool,
) -> Result<(), OpError> {
    let Some((key, sessions)) = dispatched(conn, run).ok().flatten().filter(|_| delivered) else {
        return Ok(());
    };
    let now = read_agent(conn, chat)?;
    let current = key == now.key
        && sessions
            .iter()
            .any(|id| *id == now.native.0 || Some(id) == now.resume.as_ref().map(|r| &r.0));

    if !current {
        return record_seen_run(conn, chat, &key, run);
    }

    record_seen(conn, chat)?;
    conn.execute(
        "UPDATE conversations SET pending_switch = NULL WHERE conversation_id = ?1",
        params![chat.to_string()],
    )?;

    Ok(())
}
