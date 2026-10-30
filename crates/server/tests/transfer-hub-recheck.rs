#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::{ConversationId, TransferId};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use support::client::Client;
use support::flow::create_conversation;
use support::hub::{device_id, dir, markhor, mint};
use support::server::TestServer;
use support::transfer_world::move_world;

const LOCK_BODY: &str = r#"{"target_name":"mac"}"#;

/* headers and half the body are in; the rest waits for the caller */
async fn paused_lock(server: &TestServer, token: &str, chat: ConversationId) -> TcpStream {
    let id = TransferId::new_v7();
    let head = format!(
        "POST /v1/transfers/{id}/source/{chat}/lock HTTP/1.1\r\nHost: {}\r\n\
         Authorization: Bearer {token}\r\nContent-Type: application/json\r\n\
         Connection: close\r\nContent-Length: {}\r\n\r\n",
        server.addr,
        LOCK_BODY.len()
    );
    let mut stream = TcpStream::connect(server.addr).await.unwrap();

    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(&LOCK_BODY.as_bytes()[..8]).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    stream
}

async fn finish_lock(mut stream: TcpStream) -> (u16, String) {
    stream.write_all(&LOCK_BODY.as_bytes()[8..]).await.unwrap();

    let mut reply = String::new();

    stream.read_to_string(&mut reply).await.unwrap();

    let status = reply.split(' ').nth(1).unwrap().parse().unwrap();

    (status, reply)
}

async fn chat_stays_unlocked(host: &Client, chat: ConversationId) {
    let renamed = host
        .post(
            &format!("/v1/conversations/{chat}/title"),
            &json!({ "title": "free" }),
        )
        .await;

    assert_eq!(renamed.status, 200, "the chat was locked: {}", renamed.body);
}

#[tokio::test]
async fn a_lock_paused_before_its_body_is_refused_if_the_hub_mark_is_switched_off() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let chat = create_conversation(&mac.client()).await;
    let token = mint(mac, "vps-hub", &["--hub"]);
    let id = device_id(mac, "vps-hub");
    let paused = paused_lock(mac, &token, chat).await;

    markhor(&[
        "device",
        "hub",
        &id,
        "off",
        "--data-dir",
        dir(&mac.data_dir),
    ])
    .unwrap();

    let (status, reply) = finish_lock(paused).await;

    assert_eq!(status, 403, "{reply}");
    assert!(reply.contains("hub_only"), "{reply}");
    chat_stays_unlocked(&mac.client(), chat).await;
}

#[tokio::test]
async fn a_lock_paused_before_its_body_is_refused_if_the_device_is_revoked() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let chat = create_conversation(&mac.client()).await;
    let token = mint(mac, "vps-hub", &["--hub"]);
    let id = device_id(mac, "vps-hub");
    let paused = paused_lock(mac, &token, chat).await;

    markhor(&["device", "revoke", &id, "--data-dir", dir(&mac.data_dir)]).unwrap();

    let (status, reply) = finish_lock(paused).await;

    assert_eq!(status, 403, "{reply}");
    chat_stays_unlocked(&mac.client(), chat).await;
}

#[tokio::test]
async fn a_lock_paused_before_its_body_fails_closed_if_the_device_file_becomes_unreadable() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let chat = create_conversation(&mac.client()).await;
    let token = mint(mac, "vps-hub", &["--hub"]);
    let paused = paused_lock(mac, &token, chat).await;

    std::fs::write(mac.data_dir.join("devices.json"), "{ not json").unwrap();

    let (status, reply) = finish_lock(paused).await;

    assert_eq!(status, 503, "{reply}");
    chat_stays_unlocked(&mac.client(), chat).await;
}
