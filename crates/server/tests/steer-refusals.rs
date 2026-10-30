#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Point;
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};

use support::client::Client;
use support::flow::page;
use support::steer::{live_turn, steer};

#[tokio::test]
async fn after_stop_a_steer_is_refused_and_nothing_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let stop = serde_json::json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": live.run,
    });
    let path = format!("/v1/conversations/{}/commands", live.chat);

    assert_eq!(client.post(&path, &stop).await.status, 201);

    let refused = steer(
        &client,
        live.chat,
        CommandId::new_v7(),
        live.run,
        "too late",
    )
    .await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.value()["error"], "run_mismatch");
    assert!(live.adapter.steers().is_empty());
    assert_queue_empty(&client, live.chat).await;
}

async fn assert_queue_empty(client: &Client, chat: ConversationId) {
    let blocks = page(client, chat).await.blocks;
    let queued = blocks.iter().any(|block| {
        matches!(
            block.kind,
            BlockKind::UserText {
                status: CommandStatus::Queued,
                ..
            }
        )
    });

    assert!(!queued, "a refused steer never becomes a queue row");
}

#[tokio::test]
async fn empty_slash_and_attachment_steers_are_rejected_before_storing() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let path = format!("/v1/conversations/{}/commands", live.chat);
    let mut with_file = support::steer::steer_body(CommandId::new_v7(), live.run, "look");
    let mut bad_model = support::steer::steer_body(CommandId::new_v7(), live.run, "x");

    with_file["attachments"] = serde_json::json!([uuid::Uuid::now_v7()]);
    bad_model["settings"]["model"] = serde_json::json!("-rf");

    for body in [
        support::steer::steer_body(CommandId::new_v7(), live.run, "   "),
        support::steer::steer_body(CommandId::new_v7(), live.run, "/compact"),
        with_file,
        bad_model,
    ] {
        let reply = client.post(&path, &body).await;

        assert_eq!(reply.status, 400, "{}", reply.body);
    }

    live.adapter.barriers().release(Point::MidStream);
    assert!(live.adapter.steers().is_empty());
}
