use std::sync::Arc;

use markhor_adapter_fake::{FakeAdapter, Point, Script};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::json;

use crate::support::client::Client;
use crate::support::flow::{create_conversation, send_new, wait_status};

pub async fn edit(client: &Client, command: CommandId, text: &str) -> u16 {
    let path = format!("/v1/commands/{command}/edit");

    client.post(&path, &json!({ "text": text })).await.status
}

pub async fn move_before(client: &Client, command: CommandId, before: Option<CommandId>) -> u16 {
    let path = format!("/v1/commands/{command}/move");

    client
        .post(&path, &json!({ "before": before }))
        .await
        .status
}

pub async fn set_controls(client: &Client, chat: ConversationId, body: serde_json::Value) -> u16 {
    let path = format!("/v1/conversations/{chat}/settings");

    client.post(&path, &body).await.status
}

pub async fn controls_flow(client: &Client, adapter: &Arc<FakeAdapter>) -> ConversationId {
    let chat = create_conversation(client).await;
    let controls = json!({ "permission_mode": "full_access", "plan": "on", "effort": "high" });

    assert_eq!(set_controls(client, chat, controls).await, 200);

    adapter.barriers().arm(Point::MidStream);
    adapter.push_script(
        Script::new()
            .session()
            .barrier(Point::MidStream)
            .completed(),
    );

    let held = send_new(client, chat, "hold the queue").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let first = send_new(client, chat, "first as typed").await;
    let second = send_new(client, chat, "second").await;
    let third = send_new(client, chat, "third").await;

    assert_eq!(edit(client, first, "first as edited").await, 200);
    assert_eq!(move_before(client, third, Some(first)).await, 200);
    assert_eq!(move_before(client, third, Some(first)).await, 200, "replay");
    assert_eq!(edit(client, held, "too late").await, 400, "already running");

    let back = json!({ "permission_mode": "ask", "plan": "off", "effort": "default" });

    assert_eq!(set_controls(client, chat, back).await, 200);
    adapter.barriers().release(Point::MidStream);
    wait_status(client, chat, second, CommandStatus::Completed).await;

    let starts = adapter.starts();
    let mine: Vec<(String, TurnControls)> = starts[starts.len() - 4..]
        .iter()
        .map(|start| (start.text.clone(), start.controls.clone()))
        .collect();
    let before_change = TurnControls {
        permission_mode: PermissionMode::FullAccess,
        plan: PlanMode::On,
        effort: Some("high".to_owned()),
        options: Default::default(),
    };
    let after_change = TurnControls {
        permission_mode: PermissionMode::Ask,
        plan: PlanMode::Off,
        effort: None,
        options: Default::default(),
    };

    assert_eq!(
        mine,
        vec![
            ("hold the queue".to_owned(), before_change),
            ("third".to_owned(), after_change.clone()),
            ("first as edited".to_owned(), after_change.clone()),
            ("second".to_owned(), after_change),
        ],
        "moves and edits decide what runs; controls apply from the next turn"
    );

    chat
}
