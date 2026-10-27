use rusqlite::Connection;
use zenro_contract::ids::ConversationId;

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

/* unknown steer fences until resolved; +run_id keeps the partial index */
pub const READY: &str = "q.status = 'queued' AND c.queue_paused_reason IS NULL
    AND NOT EXISTS (SELECT 1 FROM command_states a WHERE a.conversation_id = q.conversation_id
                    AND a.status IN ('dispatching', 'running'))
    AND NOT EXISTS (SELECT 1 FROM chat_moves m WHERE m.conversation_id = q.conversation_id
                    AND m.direction = 'to')
    AND NOT EXISTS (SELECT 1 FROM command_states u JOIN receipts s ON s.command_id = u.command_id
                    WHERE u.conversation_id = q.conversation_id AND u.status = 'dispatch_unknown'
                    AND +u.run_id IS NULL
                    AND COALESCE(u.steer_run_id, s.expected_run_id) IS NOT NULL)";

pub struct ReadyChat {
    pub id: ConversationId,
    pub folder: String,
    pub harness: String,
}

pub fn ready_conversations(conn: &Connection) -> Result<Vec<ReadyChat>, OpError> {
    let sql = format!(
        "SELECT DISTINCT q.conversation_id, c.cwd, c.harness FROM command_states q
         JOIN conversations c ON c.conversation_id = q.conversation_id WHERE {READY}"
    );
    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut ready = Vec::new();

    for row in rows {
        let (id, folder, harness) = row?;

        ready.push(ReadyChat {
            id: ConversationId(parse_uuid(&id)?),
            folder,
            harness,
        });
    }

    Ok(ready)
}

#[cfg(test)]
#[path = "queue-ready-tests.rs"]
mod tests;
