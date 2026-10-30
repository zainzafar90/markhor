use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::block::{ConversationList, ConversationStatus};
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use crate::support::client::Client;
use crate::support::flow::WAIT;

pub async fn queue_state(
    client: &Client,
    conversation: ConversationId,
) -> (ConversationStatus, Option<String>) {
    let list: ConversationList = client.get("/v1/conversations").await.json();
    let summary = list
        .conversations
        .into_iter()
        .find(|summary| summary.conversation_id == conversation)
        .unwrap();

    (summary.status, summary.queue_paused_reason)
}

pub async fn resume(client: &Client, conversation: ConversationId) -> u16 {
    client
        .post(
            &format!("/v1/conversations/{conversation}/queue/resume"),
            &json!({}),
        )
        .await
        .status
}

pub async fn resolve(client: &Client, command: CommandId, action: &str) -> (u16, Value) {
    let reply = client
        .post(
            &format!("/v1/commands/{command}/resolve"),
            &json!({ "action": action }),
        )
        .await;

    (reply.status, reply.value())
}

pub fn starts_of(adapter: &Arc<FakeAdapter>, text: &str) -> usize {
    adapter
        .starts()
        .iter()
        .filter(|start| start.text == text)
        .count()
}

pub async fn reached(barriers: &Barriers, point: Point) {
    tokio::time::timeout(WAIT, barriers.wait_reached(point))
        .await
        .expect("barrier reached");
}
