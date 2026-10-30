use markhor_adapter_fake::{FakeAdapter, HANG_DIRECTIVE, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::{ConversationList, ConversationSummary};
use markhor_contract::command::CommandStatus;
use markhor_contract::conversation_outcome::LastRunOutcome;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use crate::support::client::Client;
use crate::support::flow::{create_conversation, send_new, wait_status};

/* a client that reads the outcome fields */
pub const NEW_CLIENT: [(&str, &str); 1] = [("Accept", "application/json; markhor-summary=1")];

pub async fn list_value(client: &Client, headers: &[(&str, &str)]) -> Value {
    client
        .send("GET", "/v1/conversations", headers, None)
        .await
        .value()
}

pub async fn summary(client: &Client, id: ConversationId) -> ConversationSummary {
    let reply = client
        .send("GET", "/v1/conversations", &NEW_CLIENT, None)
        .await;
    let list: ConversationList = reply.json();

    list.conversations
        .into_iter()
        .find(|item| item.conversation_id == id)
        .unwrap()
}

pub async fn outcome(client: &Client, id: ConversationId) -> Option<LastRunOutcome> {
    summary(client, id).await.last_run_outcome
}

pub async fn failed_chat(client: &Client, adapter: &FakeAdapter, error: &str) -> ConversationId {
    let id = create_conversation(client).await;

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some(error)),
    );

    let command = send_new(client, id, "break").await;

    wait_status(client, id, command, CommandStatus::Failed).await;

    id
}

pub async fn interrupted_chat(client: &Client, adapter: &FakeAdapter) -> ConversationId {
    let id = create_conversation(client).await;
    let running = send_new(client, id, &format!("{HANG_DIRECTIVE} stop me")).await;

    wait_status(client, id, running, CommandStatus::Running).await;

    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": adapter.starts().last().unwrap().run_id,
    });

    client
        .post(&format!("/v1/conversations/{id}/commands"), &interrupt)
        .await;
    wait_status(client, id, running, CommandStatus::Interrupted).await;

    id
}

pub async fn completed_chat(client: &Client) -> ConversationId {
    let id = create_conversation(client).await;
    let command = send_new(client, id, "hello").await;

    wait_status(client, id, command, CommandStatus::Completed).await;

    id
}
