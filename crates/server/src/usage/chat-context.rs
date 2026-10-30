use markhor_contract::context_window::{Compacted, Compaction, ContextFill};
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* ponytail: last 20 runs; older readings are stale anyway */
pub const CONTEXT_READINGS_SQL: &str = "
SELECT j.type, json_extract(j.envelope, '$.data')
FROM (SELECT c.run_id, b.ordinal FROM blocks b
      JOIN command_states c ON c.command_id = b.command_id
      WHERE b.conversation_id = ?1 AND b.kind = 'user_text' AND c.run_id IS NOT NULL
      ORDER BY b.ordinal DESC LIMIT 20) r
JOIN journal j ON j.type IN ('run.context', 'run.compacted') AND j.run_id = r.run_id
ORDER BY r.ordinal DESC, j.seq DESC
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    Fill(ContextFill),
    Compacted(Compaction),
}

/* newest first; a compaction resets the fill */
pub fn current_context(readings: &[Reading]) -> Option<ContextFill> {
    let (latest, older) = readings.split_first()?;

    match latest {
        Reading::Fill(fill) => Some(*fill),
        Reading::Compacted(compaction) => Some(ContextFill {
            used_tokens: compaction.after_tokens?,
            window_tokens: last_window(older),
        }),
    }
}

fn last_window(readings: &[Reading]) -> Option<u64> {
    readings.iter().find_map(|reading| match reading {
        Reading::Fill(fill) => fill.window_tokens,
        Reading::Compacted(_) => None,
    })
}

pub fn chat_context(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Option<ContextFill>, OpError> {
    let mut statement = conn.prepare_cached(CONTEXT_READINGS_SQL)?;
    let rows = statement.query_map(params![conversation_id.to_string()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut readings = Vec::new();

    for row in rows {
        let (kind, data) = row?;

        readings.push(reading(&kind, &data)?);
    }

    Ok(current_context(&readings))
}

fn reading(kind: &str, data: &str) -> Result<Reading, OpError> {
    if kind == "run.compacted" {
        let compacted: Compacted = serde_json::from_str(data)?;

        return Ok(Reading::Compacted(compacted.compaction));
    }

    Ok(Reading::Fill(serde_json::from_str(data)?))
}

#[cfg(test)]
#[path = "chat-context-tests.rs"]
mod tests;
