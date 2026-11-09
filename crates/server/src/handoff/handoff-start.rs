use markhor_contract::ids::{CommandId, ConversationId, NativeSessionId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::handoff::key::AgentKey;
use crate::handoff::sessions::{record_seen, record_seen_through, record_started};
use crate::handoff::state::read_agent;
use crate::import::owner::claim_first_start;
use crate::op_error::OpError;
use crate::rewind::cut::settle_on_start;

/* reported session is chat's but holds nothing */
fn on_run_started(
    conn: &Connection,
    chat: ConversationId,
    session: &NativeSessionId,
) -> Result<(), OpError> {
    abandon_cut_owner(conn, chat)?;

    record_started(conn, chat, session)
}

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

/* answer means prompt and brief were received */
fn run_delivered(
    conn: &Connection,
    chat: ConversationId,
    run: RunId,
    command: CommandId,
) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM command_states WHERE command_id = ?2 AND status = 'completed')
            OR EXISTS (SELECT 1 FROM blocks WHERE conversation_id = ?3 AND run_id = ?1 AND kind IN
                ('assistant_text', 'reasoning', 'tool', 'approval', 'question'))",
        params![run.to_string(), command.to_string(), chat.to_string()],
        |row| row.get(0),
    )?)
}

struct Dispatched {
    key: AgentKey,
    sessions: Vec<String>,
    command: String,
}

fn dispatched(conn: &Connection, run: RunId) -> Result<Option<Dispatched>, OpError> {
    type Row = (
        String,
        Option<String>,
        Option<String>,
        String,
        Option<String>,
        String,
    );

    let row: Option<Row> = conn
        .query_row(
            "SELECT COALESCE(d.harness, r.harness), d.acp_agent, d.account_id, d.native_session_id,
                (SELECT json_extract(j.envelope, '$.data.native_session_id') FROM journal j
                 WHERE j.run_id = d.run_id AND j.type = 'run.started'
                 ORDER BY j.seq DESC LIMIT 1),
                d.command_id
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
                    row.get(5)?,
                ))
            },
        )
        .optional()?;

    row.map(|(harness, acp, account, native, reported, command)| {
        Ok(Dispatched {
            key: AgentKey::from_columns(&harness, acp, account)?,
            sessions: std::iter::once(native).chain(reported).collect(),
            command,
        })
    })
    .transpose()
}

fn ordinal_of(
    conn: &Connection,
    chat: ConversationId,
    block: &str,
) -> Result<Option<i64>, OpError> {
    Ok(conn
        .query_row(
            "SELECT ordinal FROM blocks WHERE conversation_id = ?1 AND block_id = ?2",
            params![chat.to_string(), block],
            |row| row.get(0),
        )
        .optional()?)
}

/* pick spent only by the run carrying it */
fn on_run_settled(
    conn: &Connection,
    chat: ConversationId,
    run: RunId,
    delivered: bool,
) -> Result<(), OpError> {
    if !delivered {
        return Ok(());
    }

    let Some(sent) = dispatched(conn, run)? else {
        return Ok(());
    };
    let chat_agent = read_agent(conn, chat)?;
    let prompt = ordinal_of(conn, chat, &format!("cmd:{}", sent.command))?;
    let same = sent.key == chat_agent.key
        && sent.sessions.iter().any(|id| {
            *id == chat_agent.native.0 || Some(id) == chat_agent.resume.as_ref().map(|r| &r.0)
        });
    let pick = chat_agent.pending.as_ref().map(|p| p.divider.as_deref());
    let carried = match (pick, prompt) {
        (Some(Some(divider)), Some(prompt)) => {
            ordinal_of(conn, chat, divider)?.is_some_and(|divided| divided < prompt)
        }
        _ => false,
    };

    if same && (pick.is_none() || carried) {
        record_seen(conn, chat)?;

        if carried {
            conn.execute(
                "UPDATE conversations SET pending_switch = NULL WHERE conversation_id = ?1",
                params![chat.to_string()],
            )?;
        }

        return Ok(());
    }

    match prompt {
        Some(prompt) => record_seen_through(conn, chat, (&sent.key, &sent.sessions), prompt),
        None => Ok(()),
    }
}

/* shared by live recording and replay */
pub fn project_run_started(
    conn: &Connection,
    chat: ConversationId,
    session: &NativeSessionId,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET resume_session_id = ?2 WHERE conversation_id = ?1",
        params![chat.to_string(), session.0],
    )?;
    claim_first_start(conn, chat, &session.0)?;
    /* before settle_on_start clears the cut */
    on_run_started(conn, chat, session)?;

    settle_on_start(conn, chat)
}

/* shared by live recording and replay */
pub fn project_run_settled(
    conn: &Connection,
    chat: ConversationId,
    run: RunId,
    command: CommandId,
) -> Result<(), OpError> {
    let delivered = run_delivered(conn, chat, run, command)?;

    on_run_settled(conn, chat, run, delivered)
}
