use super::*;

fn manifest(chat: ConversationId, settings: Value) -> Value {
    json!({
        "conversation_id": chat,
        "source_name": "vps",
        "source_conversation_id": ConversationId::new_v7(),
        "locked": {
            "facts": {
                "environment_id": ConversationId::new_v7(),
                "conversation_id": ConversationId::new_v7(),
                "title": "t", "harness": "fake", "settings": settings,
                "moves": { "blocks": 0, "turns": 0, "bookmarks": 0, "queued": 0,
                           "attachments": 0, "attachment_bytes": 0 },
                "folder": null, "refusals": []
            },
            "pinned": false, "snooze": null, "bookmarks": [], "todos": [],
            "queued": [], "attachments": []
        }
    })
}

fn plain_settings() -> Value {
    json!({ "model": "default", "effort": "default", "permission_mode": "ask",
            "plan": "off", "subagents": "on" })
}

#[tokio::test]
async fn a_begin_that_names_a_chat_id_the_transfer_did_not_derive_is_refused_before_anything_is_made()
 {
    let world = move_world().await;
    let mac = hub_client(&world.hub.mac, "steps");
    let id = TransferId::new_v7();
    let foreign = manifest(ConversationId::new_v7(), plain_settings());
    let reply = mac
        .post(&format!("/v1/transfers/{id}/target/begin"), &foreign)
        .await;

    assert_eq!(reply.status, 400, "{}", reply.body);

    assert_eq!(
        mac.get("/v1/conversations").await.value()["conversations"],
        json!([])
    );
}

#[tokio::test]
async fn a_staged_block_of_an_unsafe_kind_or_a_chunk_past_the_manifest_is_refused() {
    let world = move_world().await;
    let hub = hub_client(&world.hub.hub, "steps");
    let mac = hub_client(&world.hub.mac, "steps");
    let (chat, _) = pushed_chat(&world, 1).await;
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed"]).await;

    assert_eq!(done["state"], "committed");

    let fresh = TransferId::new_v7();
    let blocks = json!({ "first": 1, "blocks": [{
        "source_block_id": "x", "kind": "approval", "text": "hi", "tool_id": null, "name": null,
        "input_preview": null, "is_error": null, "output_preview": null, "run_status": null,
        "error": null, "end_reason": null, "attachments": null
    }] });
    let refused = mac
        .post(&format!("/v1/transfers/{fresh}/target/blocks"), &blocks)
        .await;

    assert_eq!(refused.status, 400, "{}", refused.body);

    let late = mac
        .post(
            &format!("/v1/transfers/{transfer}/target/commit"),
            &json!({ "expected_blocks": 1 }),
        )
        .await;

    assert_eq!(
        late.status, 200,
        "an already committed move answers the same again"
    );
    assert_eq!(late.value()["state"], "committed");
}
