use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::parked_step::ParkedStep;
use rusqlite::Connection;

use crate::command::receipt::parse_uuid;
use crate::notes::burst_step::record_burst_step;
use crate::op_error::OpError;
use crate::run::step_scope::StepScope;
use crate::store::open::EnvironmentMeta;

/* boot: every burst's agent is gone */
pub fn close_open_bursts(conn: &Connection, meta: EnvironmentMeta) -> Result<usize, OpError> {
    let mut statement = conn.prepare(
        "SELECT conversation_id, run_id, tool_id FROM blocks
         WHERE kind = 'tool' AND command_id IS NULL AND run_id IS NOT NULL
           AND is_error IS NULL AND output_preview IS NULL
         ORDER BY conversation_id, ordinal",
    )?;
    let open = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    drop(statement);

    for (chat, run, tool_id) in &open {
        let scope = StepScope {
            meta,
            conversation_id: ConversationId(parse_uuid(chat)?),
            command_id: None,
            run_id: RunId(parse_uuid(run)?),
        };

        record_burst_step(conn, &scope, ParkedStep::interrupted(tool_id.clone()), &[])?;
    }

    Ok(open.len())
}

#[cfg(test)]
#[path = "notes-burst-close-tests.rs"]
mod tests;
