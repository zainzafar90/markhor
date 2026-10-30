use markhor_contract::ids::ConversationId;
use markhor_contract::rewind::Rewound;
use rusqlite::{Connection, params};

use crate::handoff::apply::apply_switched;
use crate::handoff::key::AgentKey;
use crate::handoff::sessions::{mark_stale, unmark_stale};
use crate::handoff::state::read_agent;
use crate::op_error::OpError;
use crate::rewind::rows::RewindRow;

fn keys_json(keys: &[AgentKey]) -> Result<String, OpError> {
    let triples: Vec<(&str, String, String)> = keys
        .iter()
        .map(|key| (key.harness.as_str(), key.acp_column(), key.account_column()))
        .collect();

    Ok(serde_json::to_string(&triples)?)
}

pub fn keys_from_json(text: Option<&str>) -> Result<Vec<AgentKey>, OpError> {
    /* rows written before accounts hold two columns */
    let rows: Vec<Vec<String>> = match text {
        Some(text) => serde_json::from_str(text)?,
        None => Vec::new(),
    };

    rows.into_iter()
        .map(|row| {
            let [harness, acp, rest @ ..] = row.as_slice() else {
                return Err(OpError::Persistence(
                    "a stored stale key is short".to_owned(),
                ));
            };

            AgentKey::from_columns(
                harness,
                (!acp.is_empty()).then(|| acp.clone()),
                rest.first().cloned(),
            )
        })
        .collect()
}

/* in the rewind's own write: move the agent, mark the sessions that saw hidden turns */
pub fn on_rewound(
    conn: &Connection,
    chat: ConversationId,
    rewound: &Rewound,
    floor: u64,
) -> Result<(), OpError> {
    let before = read_agent(conn, chat)?;
    let keep = match &rewound.agent {
        Some(switched) => AgentKey::of(&switched.agent),
        None => before.key.clone(),
    };

    if let Some(switched) = &rewound.agent {
        apply_switched(conn, chat, switched)?;
    }

    let marked = mark_stale(conn, chat, floor, &keep)?;
    let prior = rewound
        .agent
        .as_ref()
        .map(|_| serde_json::to_string(&before.snapshot()))
        .transpose()?;

    conn.execute(
        "UPDATE rewinds SET prior_agent = ?2, stale_keys = ?3 WHERE rewind_id = ?1",
        params![rewound.rewind_id.to_string(), prior, keys_json(&marked)?],
    )?;

    Ok(())
}

/* undo puts the agent, its session and the stale marks back */
pub fn on_undone(conn: &Connection, row: &RewindRow) -> Result<(), OpError> {
    if let Some(prior) = &row.prior_agent {
        apply_switched(conn, row.conversation_id, prior)?;
    }

    unmark_stale(conn, row.conversation_id, &row.stale_keys)
}
