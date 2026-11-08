use markhor_contract::handoff::ControlSet;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use rusqlite::{Connection, params};

use crate::conversation::create::Stored;
use crate::handoff::controls::carry;
use crate::handoff::key::AgentKey;
use crate::handoff::rewind::TurnAgent;
use crate::handoff::state::read_agent;
use crate::op_error::OpError;

pub fn later_runs_of(
    conn: &Connection,
    chat: ConversationId,
    after_ordinal: u64,
    (key, session): (&AgentKey, Option<&NativeSessionId>),
) -> Result<Vec<RunId>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT q.run_id FROM blocks b
         JOIN command_states q ON q.command_id = b.command_id
         JOIN receipts r ON r.command_id = q.command_id
         JOIN run_dispatches d ON d.run_id = q.run_id
         WHERE b.conversation_id = ?1 AND b.kind = 'user_text' AND b.rewind_id IS NULL
           AND b.ordinal > ?2 AND r.kind = 'queue_next' AND q.run_id IS NOT NULL
           AND q.status IN ('completed', 'failed', 'interrupted', 'dispatch_unknown')
           AND COALESCE(d.harness, r.harness) = ?3
           AND (?4 = '' OR COALESCE(d.acp_agent, '') = ?4)
           AND COALESCE(d.account_id, '') = ?5
           AND (?6 = '' OR ?6 = COALESCE(
               (SELECT json_extract(j.envelope, '$.data.native_session_id') FROM journal j
                WHERE j.run_id = q.run_id AND j.type = 'run.started'
                ORDER BY j.seq DESC LIMIT 1), d.native_session_id))
         ORDER BY b.ordinal LIMIT 2",
    )?;

    let rows = statement.query_map(
        params![
            chat.to_string(),
            i64::try_from(after_ordinal).map_err(|_| OpError::invalid("ordinal is too large"))?,
            key.harness.as_str(),
            key.acp_column(),
            key.account_column(),
            session.map_or("", |id| id.0.as_str())
        ],
        |row| row.get::<_, String>(0),
    )?;

    let mut runs = Vec::new();

    for row in rows {
        runs.push(RunId(crate::command::receipt::parse_uuid(&row?)?));
    }

    Ok(runs)
}

/* divider belongs to its turn; folds with it */

pub fn fork_agent(
    conn: &Connection,
    chat: ConversationId,
    stored: &mut Stored,
    agent: &TurnAgent,
) -> Result<ControlSet, OpError> {
    let (_, from) = read_agent(conn, chat)?.baseline();
    let carried = carry(&from, &agent.key, None, true)?;

    stored.harness = agent.key.harness;
    stored.acp_agent = agent.key.acp_agent.clone();
    stored.account_id = agent.key.account;
    stored.default_model = agent.model.clone();

    Ok(carried.controls)
}

pub fn set_controls(
    conn: &Connection,
    chat: ConversationId,
    controls: &ControlSet,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET permission_mode = ?2, plan = ?3, effort = ?4
         WHERE conversation_id = ?1",
        params![
            chat.to_string(),
            controls.permission_mode.as_str(),
            controls.plan.as_str(),
            controls.effort
        ],
    )?;

    Ok(())
}
