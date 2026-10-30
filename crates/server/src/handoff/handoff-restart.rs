use markhor_contract::event::Event;
use markhor_contract::ids::{ConversationId, NativeSessionId};
use rusqlite::{Connection, params};

use crate::handoff::apply::apply_switched;
use crate::handoff::plan::{Pick, Plan, PlanInput, plan_switch};
use crate::handoff::sessions::find_entry;
use crate::handoff::state::{has_history, read_agent};
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* a retired session is replaced by a fresh one that gets the chat as a brief,
exactly as picking the same agent fresh does; apply_switched clears the flag */
pub fn restart_if_retired(
    conn: &Connection,
    meta: EnvironmentMeta,
    chat: ConversationId,
) -> Result<(), OpError> {
    let retired: bool = conn.query_row(
        "SELECT retire_session FROM conversations WHERE conversation_id = ?1",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    if !retired {
        return Ok(());
    }

    let agent = read_agent(conn, chat)?;
    let pick = Pick {
        target: agent.key.clone(),
        model: None,
        effort: None,
        fresh: true,
    };
    let input = PlanInput {
        chat: &agent,
        pick: &pick,
        entry: find_entry(conn, chat, &agent.key)?,
        has_history: has_history(conn, chat)?,
        new_session: NativeSessionId(uuid::Uuid::now_v7().to_string()),
    };
    let Plan::Switch(switched) = plan_switch(&input)? else {
        return Err(OpError::Persistence(
            "a retired session produced no fresh one".to_owned(),
        ));
    };

    apply_switched(conn, chat, &switched)?;

    let event = NewEvent {
        conversation_id: chat,
        run_id: None,
        command_id: None,
        event: Event::ConversationAgentSwitched(*switched),
    };

    append(conn, meta, &now(conn)?, event).map(|_| ())
}
