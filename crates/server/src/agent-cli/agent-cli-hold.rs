use zenro_contract::ids::ConversationId;

use crate::agent_cli::state::AgentCli;
use crate::queue::claim::ReadyChat;

/* queued until the update ends */
pub fn without_updating(
    agent_cli: &AgentCli,
    ready: Vec<ReadyChat>,
) -> Vec<(ConversationId, String)> {
    let held = agent_cli.updates.running();

    ready
        .into_iter()
        .filter(|chat| !held.iter().any(|each| each.as_str() == chat.harness))
        .map(|chat| (chat.id, chat.folder))
        .collect()
}
