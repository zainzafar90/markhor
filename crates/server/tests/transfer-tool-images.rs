#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_contract::tool_image::ToolImage;
use serde_json::Value;

use support::attachment::{PNG, get_bytes};
use support::flow::{create_conversation, page, send_new, wait_status};
use support::transfer_moves::{local, peer, start_move, wait_move};
use support::transfer_world::move_world;

#[tokio::test]
async fn kept_tool_images_follow_a_moved_chat_under_new_ids() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let chat = create_conversation(&hub).await;

    world.hub_adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "Read", r#"{"file_path":"/tmp/shot.png"}"#)
            .tool_images(
                "t1",
                vec![ToolImage {
                    media_type: "image/png".to_owned(),
                    data: PNG.to_vec(),
                }],
            )
            .tool_result("t1", false, "")
            .completed(),
    );

    let command = send_new(&hub, chat, "look").await;

    wait_status(&hub, chat, command, CommandStatus::Completed).await;

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let moved = target_of(&done);
    let kept = page(&mac, moved)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::Tool { images, .. } if !images.is_empty() => Some(images),
            _ => None,
        })
        .unwrap();
    let id = kept[0].attachment_id;
    let (status, _, stored) = get_bytes(&mac, &format!("/v1/attachments/{id}/content")).await;

    assert_eq!((status, stored.as_slice()), (200, PNG));
}

fn target_of(view: &Value) -> ConversationId {
    serde_json::from_value(view["target_conversation_id"].clone()).unwrap()
}
