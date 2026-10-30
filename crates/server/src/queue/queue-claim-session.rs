use markhor_contract::adapter::SessionCut;
use markhor_contract::ids::ConversationId;
use markhor_contract::session_cut::StoredCut;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

pub const UNBOUNDED_FORK: &str = "This fork has no recorded start point and would copy later messages. Fork again from the message you want.";

/* a stored cut decides the session: a fresh start, or a fork of the old one */
pub fn session_for(
    generated: String,
    reported: Option<String>,
    stored_cut: Option<String>,
) -> Result<(String, bool, Option<SessionCut>), OpError> {
    let cut: Option<StoredCut> = stored_cut
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?;

    Ok(match cut {
        Some(StoredCut::Fresh { new_session_id }) => (new_session_id.0, false, None),
        Some(StoredCut::Fork {
            source_session_id,
            cut,
        }) => (source_session_id.0, true, Some(cut)),
        None => (
            reported.clone().unwrap_or(generated),
            reported.is_some(),
            None,
        ),
    })
}

/* an id a dispatch already tried but never recorded may be taken; mint another */
pub fn unspent_id(
    conn: &Connection,
    conversation_id: ConversationId,
    generated: String,
    reported: Option<&String>,
) -> Result<String, OpError> {
    let tried: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM run_dispatches WHERE native_session_id = ?1)",
        params![generated],
        |row| row.get(0),
    )?;

    if reported.is_some() || !tried {
        return Ok(generated);
    }

    let fresh = uuid::Uuid::now_v7().to_string();

    conn.execute(
        "UPDATE conversations SET native_session_id = ?2 WHERE conversation_id = ?1",
        params![conversation_id.to_string(), fresh],
    )?;

    Ok(fresh)
}

/* old unsent forks, restored by rebuild */
pub fn is_unbounded(cut: Option<&SessionCut>) -> bool {
    cut.is_some_and(|cut| cut.drops_run.is_none() && cut.keep_until.is_none())
}

#[cfg(test)]
#[path = "queue-claim-session-tests.rs"]
mod tests;
