use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::event::Event;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{AccountId, ConversationId};
use rusqlite::{Connection, params};

use crate::handoff::apply::apply_switched;
use crate::handoff::record::{DividerOwner, write_divider};
use crate::op_error::OpError;
use crate::rebuild::blocks::EventRow;

/* the tables and columns a journal replay recreates */
pub const HANDOFF_RESET: &str = "
DELETE FROM chat_sessions;
UPDATE conversations SET pending_switch = NULL;
";

/* the agent a chat was created with; switches move it from there */
pub fn reset_agent(
    conn: &Connection,
    chat: ConversationId,
    harness: Harness,
    acp_agent: Option<&AcpAgentId>,
    account: Option<AccountId>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET harness = ?2, acp_agent = ?3, account_id = ?4
         WHERE conversation_id = ?1",
        params![
            chat.to_string(),
            harness.as_str(),
            acp_agent.map(|id| id.as_str()),
            account.map(|id| id.to_string())
        ],
    )?;

    Ok(())
}

/* one arm for both handoff events; rebuild calls it in journal order */
pub fn replay_handoff_event(
    conn: &Connection,
    row: &EventRow,
    event: Event,
) -> Result<(), OpError> {
    match event {
        Event::ConversationAgentSwitched(switched) => {
            apply_switched(conn, row.conversation_id, &switched)
        }
        Event::RunHandoff(handoff) => {
            let owner = DividerOwner {
                conversation_id: row.conversation_id,
                command_id: row.command()?,
                run_id: row.run()?,
            };

            write_divider(conn, &owner, &handoff)
        }
        other => Err(OpError::Persistence(format!(
            "handoff replay was handed {other:?}"
        ))),
    }
}
