#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::attachment::{PNG, upload};
use support::control::resume;
use support::flow::{create_conversation, queue_next, send_new, wait_status};
use support::transfer_moves::{local, peer, start_move, wait_move, wait_starts};
use support::transfer_world::move_world;

fn target_chat(view: &Value) -> ConversationId {
    serde_json::from_value(view["target_conversation_id"].clone()).unwrap()
}

#[tokio::test]
async fn a_queued_image_sent_as_a_file_still_goes_as_a_file_after_the_move() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let chat = create_conversation(&hub).await;

    world.hub_adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let failed = send_new(&hub, chat, "fails").await;

    wait_status(&hub, chat, failed, CommandStatus::Failed).await;

    let image = upload(&hub, chat, "shot.png", "image", "image/png", PNG).await;
    let command = CommandId::new_v7();
    let mut body = queue_next(command, "see this");

    body["attachments"] = json!([image]);
    body["images_as_files"] = json!(true);

    let sent = hub
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await;

    assert_eq!(sent.status, 201, "{}", sent.body);

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");
    assert_eq!(resume(&mac, target_chat(&done)).await, 200);
    assert!(wait_starts(&world.mac_adapter, 1).await);

    let start = world.mac_adapter.starts().remove(0);

    assert!(start.images.is_empty(), "the image must not go natively");
    assert!(start.text.contains("shot.png"), "{}", start.text);
}
