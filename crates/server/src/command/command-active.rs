use markhor_contract::ids::{ConversationId, RunId};
use rusqlite::{Connection, OptionalExtension};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

/* the statuses of a command whose agent is live; matches the one_active_run index */
macro_rules! active_statuses {
    () => {
        "('dispatching', 'running')"
    };
}

pub(crate) use active_statuses;

/* the run holding the chat's agent, if any */
pub fn active_run(conn: &Connection, chat: ConversationId) -> Result<Option<RunId>, OpError> {
    let run: Option<String> = conn
        .query_row(
            concat!(
                "SELECT run_id FROM command_states WHERE conversation_id = ?1
                 AND status IN ",
                active_statuses!(),
                " AND run_id IS NOT NULL"
            ),
            [chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    run.map(|id| parse_uuid(&id).map(RunId)).transpose()
}
