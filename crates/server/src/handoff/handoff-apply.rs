use markhor_contract::handoff::AgentSwitched;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::handoff::pending::{StoredPending, encode};
use crate::import::owner::claim_first_start;
use crate::op_error::OpError;

/* one write shared by pick, rewind, undo, rebuild */
pub fn apply_switched(
    conn: &Connection,
    chat: ConversationId,
    switched: &AgentSwitched,
) -> Result<(), OpError> {
    let pending = switched.pending.clone().map(StoredPending::new);

    let acp = switched
        .agent
        .acp_agent
        .as_ref()
        .map(|id| id.as_str().to_owned());

    let changed = conn.execute(
        "UPDATE conversations SET harness = ?2, acp_agent = ?3, default_model = ?4,
             permission_mode = ?5, plan = ?6, effort = ?7, native_session_id = ?8,
             resume_session_id = ?9, pending_switch = ?10, account_id = ?11,
             retire_session = 0
         WHERE conversation_id = ?1",
        params![
            chat.to_string(),
            switched.agent.harness.as_str(),
            acp,
            switched.agent.model,
            switched.controls.permission_mode.as_str(),
            switched.controls.plan.as_str(),
            switched.controls.effort,
            switched.session.native_session_id.0,
            switched.session.resume_session_id.as_ref().map(|id| &id.0),
            encode(pending.as_ref())?,
            switched.agent.account.map(|id| id.to_string()),
        ],
    )?;

    if changed != 1 {
        return Err(OpError::Persistence(format!(
            "switch names conversation {chat}, which has no row"
        )));
    }

    if let Some(resume) = &switched.session.resume_session_id {
        claim_first_start(conn, chat, &resume.0)?;
    }

    Ok(())
}
