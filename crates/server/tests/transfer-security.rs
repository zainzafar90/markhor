#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::{ConversationId, TransferId};
use serde_json::{Value, json};

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use support::attachment::upload;
use support::flow::{create_conversation, queue_next, wait_status};
use support::hub::hub_client;
use support::transfer_moves::{local, peer, start_move, wait_move};
use support::transfer_world::{move_world, pushed_chat};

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

#[path = "transfer/transfer-manifest-security.rs"]
mod manifest_security;
