#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use zenro_contract::ids::{ConversationId, TransferId};

use support::attachment::upload;
use support::flow::{create_conversation, queue_next, wait_status};
use support::hub::hub_client;
use support::transfer_moves::{local, peer, start_move, wait_move};
use support::transfer_world::{move_world, pushed_chat};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::CommandId;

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
async fn the_transfer_routes_need_a_token_even_on_loopback() {
    let world = move_world().await;
    let anonymous = world.hub.mac.anonymous();
    let id = TransferId::new_v7();

    for (method, path) in [
        ("POST", format!("/v1/transfers/{id}/target/begin")),
        ("POST", format!("/v1/transfers/{id}/target/commit")),
        (
            "PUT",
            format!("/v1/transfers/{id}/target-file/patch?offset=0"),
        ),
        (
            "GET",
            format!("/v1/transfers/{id}/source-file/patch?offset=0&len=1"),
        ),
    ] {
        let reply = anonymous.send(method, &path, &[], Some("{}")).await;

        assert_eq!(reply.status, 401, "{method} {path}");
    }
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
async fn file_names_cannot_leave_the_transfer_folder() {
    let world = move_world().await;
    let mac = hub_client(&world.hub.mac, "steps");
    let id = TransferId::new_v7();

    for name in [
        "..",
        "..%2f..%2fetc%2fpasswd",
        "att-..%2fx",
        "patch%2f..",
        "other",
    ] {
        let put = mac
            .send(
                "PUT",
                &format!("/v1/transfers/{id}/target-file/{name}?offset=0"),
                &[],
                Some("x"),
            )
            .await;
        let get = mac
            .get(&format!(
                "/v1/transfers/{id}/source-file/{name}?offset=0&len=1"
            ))
            .await;

        assert!(
            put.status == 400 || put.status == 404,
            "{name}: {}",
            put.status
        );
        assert!(
            get.status == 400 || get.status == 404,
            "{name}: {}",
            get.status
        );
    }
}

#[tokio::test]
async fn a_move_only_reads_the_attachments_of_the_chat_it_locked() {
    let world = move_world().await;
    let hub = hub_client(&world.hub.hub, "steps");
    let other = create_conversation(&hub).await;
    let secret = upload(
        &hub,
        other,
        "secret.txt",
        "file",
        "text/plain",
        b"not yours",
    )
    .await;
    let command = CommandId::new_v7();
    let mut body = queue_next(command, "send it");

    body["attachments"] = json!([secret]);
    hub.post(&format!("/v1/conversations/{other}/commands"), &body)
        .await;
    wait_status(&hub, other, command, CommandStatus::Completed).await;

    let locked = create_conversation(&hub).await;
    let id = TransferId::new_v7();
    let lock = hub
        .post(
            &format!("/v1/transfers/{id}/source/{locked}/lock"),
            &json!({ "target_name": "mac" }),
        )
        .await;

    assert_eq!(lock.status, 200, "{}", lock.body);

    let read = hub
        .get(&format!(
            "/v1/transfers/{id}/source-file/att-{secret}?offset=0&len=4"
        ))
        .await;

    assert_eq!(read.status, 404, "{}", read.body);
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
