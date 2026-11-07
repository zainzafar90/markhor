use markhor_contract::ids::ConversationId;
use markhor_contract::usage::Usage;
use markhor_contract::usage_summary::ChatUsageReply;
use rusqlite::{Connection, params};

use crate::op_error::OpError;
use crate::search::read::ensure_conversation;
use crate::store::handle::Store;
use crate::usage::chat_context::chat_context;
use crate::usage::chat_mcp::chat_mcp_servers;
use crate::usage::summary_fold::tally_runs;

/* chat blocks, then point lookups: no journal scan */
pub const CHAT_RUNS_SQL: &str = "
SELECT (SELECT json_extract(u.envelope, '$.data') FROM journal u
        WHERE u.type = 'run.usage' AND u.run_id = c.run_id ORDER BY u.seq DESC LIMIT 1)
FROM blocks b JOIN command_states c ON c.command_id = b.command_id
WHERE b.conversation_id = ?1 AND b.kind = 'user_text' AND c.run_id IS NOT NULL
    AND EXISTS (SELECT 1 FROM journal s WHERE s.type = 'run.started' AND s.run_id = c.run_id)
";

pub async fn chat_usage(
    store: &Store,
    conversation_id: ConversationId,
) -> Result<ChatUsageReply, OpError> {
    let environment_id = store.meta().environment_id;

    store
        .read(move |conn| {
            ensure_conversation(conn, conversation_id)?;

            let tally = tally_runs(chat_runs(conn, conversation_id)?);

            Ok(ChatUsageReply {
                environment_id,
                conversation_id,
                runs: tally.runs,
                unknown_runs: tally.unknown_runs,
                partial_runs: tally.partial_runs,
                counts: tally.counts,
                context: chat_context(conn, conversation_id)?,
                mcp_servers: chat_mcp_servers(conn, conversation_id)?,
            })
        })
        .await
}

fn chat_runs(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Vec<Option<Usage>>, OpError> {
    let mut statement = conn.prepare(CHAT_RUNS_SQL)?;
    let rows = statement.query_map(params![conversation_id.to_string()], |row| {
        row.get::<_, Option<String>>(0)
    })?;
    let mut usages = Vec::new();

    for row in rows {
        let usage = row?.map(|text| serde_json::from_str(&text)).transpose()?;

        usages.push(usage);
    }

    Ok(usages)
}

#[cfg(test)]
#[path = "chat-usage-tests.rs"]
mod tests;
