#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{ConversationId, GroupId};
use serde_json::{Value, json};

use support::attachment::{PNG, get_bytes, upload};
use support::flow::{create_conversation, page, wait_status};
use support::groups::{Target, body, post_group};
use support::transfer_moves::{local, peer, start_move, wait_move};
use support::transfer_world::move_world;

fn target_chat(view: &Value) -> ConversationId {
    serde_json::from_value(view["target_conversation_id"].clone()).unwrap()
}

/* the file belongs to the first chat; the second only links to it */
#[tokio::test]
async fn a_file_a_chat_group_chat_only_links_to_still_moves_with_its_message() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let owner = create_conversation(&hub).await;
    let image = upload(&hub, owner, "shot.png", "image", "image/png", PNG).await;
    let targets = [
        Target::new("fake").ask().adopting(owner),
        Target::new("fake").ask(),
    ];
    let mut request = body(GroupId::new_v7(), None, "in_folder", &targets);

    request["attachments"] = json!([image]);

    let reply = post_group(&hub, &request).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let linked = &targets[1];

    wait_status(&hub, linked.chat, linked.command, CommandStatus::Completed).await;

    let (transfer, _) = start_move(&hub, linked.chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let refs = page(&mac, target_chat(&done))
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::UserText { attachments, .. } if !attachments.is_empty() => Some(attachments),
            _ => None,
        })
        .unwrap();
    let id = refs[0].attachment_id;
    let (status, _, stored) = get_bytes(&mac, &format!("/v1/attachments/{id}/content")).await;

    assert_eq!(status, 200);
    assert_eq!(stored, PNG);
}
