use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use crate::support::mcp::{Caller, McpWorld};

pub async fn summary(world: &McpWorld, chat: &str) -> Value {
    let list = world.client.get("/v1/conversations").await.value();

    list["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["conversation_id"] == json!(chat))
        .cloned()
        .unwrap_or_else(|| panic!("{chat} is not listed: {list}"))
}

pub async fn start_with_lead() -> (McpWorld, Caller) {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let lead = world.caller("[fake:hang] lead").await;

    (world, lead)
}

pub fn create(key: &str, prompt: &str) -> Value {
    json!({ "key": key, "agent": "fake", "prompt": prompt })
}

pub async fn child_of(lead: &Caller, key: &str, prompt: &str) -> String {
    let made = lead.mcp.ok("create_chat", create(key, prompt)).await;

    made["chat_id"].as_str().unwrap().to_owned()
}

pub async fn wait_idle(lead: &Caller, chat: &str) -> Value {
    lead.mcp
        .ok(
            "wait_for_turn",
            json!({ "chat_id": chat, "timeout_seconds": 20 }),
        )
        .await
}

pub fn chat_id(text: &str) -> ConversationId {
    serde_json::from_value(json!(text)).unwrap()
}

pub fn create_in(key: &str, agent: &str, folder: &str) -> Value {
    json!({ "key": key, "agent": agent, "prompt": "[fake:hang] hold", "folder": folder })
}

pub async fn lead_in(world: &McpWorld, mode: &str) -> Caller {
    world.set_tools(true).await;

    let lead = world.caller("[fake:hang] lead").await;

    world.set_mode(lead.chat, mode).await;

    lead
}
