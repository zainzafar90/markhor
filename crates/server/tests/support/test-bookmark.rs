use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::timeline::TimelineTurns;
use serde_json::{Value, json};

use super::client::Client;
use super::flow::{create_conversation, send_new, wait_status};

pub async fn chat_with_turns(client: &Client, turns: usize) -> (ConversationId, Vec<CommandId>) {
    let id = create_conversation(client).await;
    let mut commands = Vec::new();

    for turn in 0..turns {
        let command = send_new(client, id, &format!("prompt {turn}")).await;

        wait_status(client, id, command, CommandStatus::Completed).await;
        commands.push(command);
    }

    (id, commands)
}

pub async fn bookmark(client: &Client, id: ConversationId, block: &str, on: bool) -> (u16, Value) {
    let body = json!({ "block_id": block, "bookmarked": on });
    let reply = client
        .post(&format!("/v1/conversations/{id}/bookmarks"), &body)
        .await;

    (reply.status, reply.value())
}

pub async fn turns(client: &Client, id: ConversationId, slots: u32) -> TimelineTurns {
    client
        .get(&format!("/v1/conversations/{id}/turns?slots={slots}"))
        .await
        .json()
}

pub fn block_id(command: CommandId) -> String {
    format!("cmd:{command}")
}
