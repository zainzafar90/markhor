use rusqlite::{Connection, params};
use zenro_contract::harness::Harness;
use zenro_contract::ids::ConversationId;

use crate::agent_cli::state::AgentCli;
use crate::op_error::OpError;

type Ready = Vec<(ConversationId, String)>;

fn chat_uses(conn: &Connection, chat: ConversationId, held: &[Harness]) -> Result<bool, OpError> {
    let harness: String = conn.query_row(
        "SELECT harness FROM conversations WHERE conversation_id = ?1",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    Ok(held.iter().any(|each| each.as_str() == harness))
}

/* chats of an agent being updated stay queued; the update's end wakes dispatch */
pub async fn without_updating(agent_cli: &AgentCli, ready: Ready) -> Result<Ready, OpError> {
    let held = agent_cli.updates.running();

    if held.is_empty() {
        return Ok(ready);
    }

    agent_cli
        .store
        .read(move |conn| {
            let mut free = Vec::new();

            for (chat, folder) in ready {
                if !chat_uses(conn, chat, &held)? {
                    free.push((chat, folder));
                }
            }

            Ok(free)
        })
        .await
}
