#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::attachment::{get_bytes, upload};
use support::bookmark::{block_id, bookmark};
use support::control::resume;
use support::flow::{create_conversation, mark, page, queue_next, send_new, wait_status};
use support::transfer_moves::{chat_of, local, peer, start_move, wait_move, wait_starts};
use support::transfer_world::move_world;

fn target_chat(view: &Value) -> ConversationId {
    serde_json::from_value(view["target_conversation_id"].clone()).unwrap()
}

#[tokio::test]
async fn queued_messages_arrive_in_order_and_paused_so_none_runs_before_a_person_looks() {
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

    let first = send_new(&hub, chat, "first queued").await;
    let second = send_new(&hub, chat, "second queued").await;
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let moved = target_chat(&done);
    let arrived = chat_of(&mac, moved).await.unwrap();

    assert!(
        arrived["queue_paused_reason"]
            .as_str()
            .unwrap()
            .starts_with("moved from"),
        "{arrived}"
    );
    assert!(world.mac_adapter.starts().is_empty(), "nothing ran yet");

    let blocks = page(&mac, moved).await.blocks;
    let mut texts: Vec<String> = blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::UserText { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();

    /* the page lists the newest block first */
    texts.reverse();

    assert!(
        texts.ends_with(&["first queued".to_owned(), "second queued".to_owned()]),
        "{texts:?}"
    );
    assert_eq!(resume(&mac, moved).await, 200);

    let ran = wait_starts(&world.mac_adapter, 2).await;

    assert!(ran, "both queued messages ran after the resume");

    let starts = world.mac_adapter.starts();

    assert!(starts[0].text.ends_with("first queued"));
    assert!(starts[1].text.ends_with("second queued"));
    let _ = (first, second);
}

#[tokio::test]
async fn attachments_arrive_whole_under_new_ids_and_the_messages_point_at_them() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let chat = create_conversation(&hub).await;
    let bytes: Vec<u8> = (0..5 * 1024 * 1024).map(|n| (n % 251) as u8).collect();
    let file = upload(
        &hub,
        chat,
        "trace.bin",
        "file",
        "application/octet-stream",
        &bytes,
    )
    .await;
    let command = CommandId::new_v7();
    let mut body = queue_next(command, "look at this");

    body["attachments"] = json!([file]);

    let sent = hub
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await;

    assert_eq!(sent.status, 201, "{}", sent.body);
    wait_status(&hub, chat, command, CommandStatus::Completed).await;

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let moved = target_chat(&done);
    let found = page(&mac, moved)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::UserText { attachments, .. } if !attachments.is_empty() => Some(attachments),
            _ => None,
        });
    let refs = found.unwrap();

    assert_eq!(refs.len(), 1);
    assert_ne!(
        refs[0].attachment_id, file,
        "a move back must not reuse the id"
    );

    let id = refs[0].attachment_id;
    let (status, _, stored) = get_bytes(&mac, &format!("/v1/attachments/{id}/content")).await;

    assert_eq!(status, 200);
    assert_eq!(stored, bytes);
}

#[tokio::test]
async fn bookmarks_pins_and_the_to_do_list_move_with_the_chat() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let chat = create_conversation(&hub).await;
    let todos = json!({ "todos": [{ "content": "Add tests", "status": "pending", "activeForm": "Adding" }] });

    world.hub_adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "TodoWrite", &todos.to_string())
            .tool_result("t1", false, "ok")
            .completed(),
    );

    let command = send_new(&hub, chat, "plan it").await;

    wait_status(&hub, chat, command, CommandStatus::Completed).await;
    assert_eq!(bookmark(&hub, chat, &block_id(command), true).await.0, 200);
    assert_eq!(
        mark(&hub, chat, json!({ "mark": "pin", "pinned": true }))
            .await
            .status,
        200
    );

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;
    let moved = target_chat(&done);
    let arrived = chat_of(&mac, moved).await.unwrap();
    let marked = mac
        .get(&format!("/v1/conversations/{moved}/bookmarks"))
        .await
        .value();
    let list = mac
        .get(&format!("/v1/conversations/{moved}/todos"))
        .await
        .value();

    assert_eq!(arrived["marks"]["pinned"], true);
    assert_eq!(marked["bookmarks"].as_array().unwrap().len(), 1, "{marked}");
    assert_eq!(list["items"][0]["text"], "Add tests", "{list}");
}
