#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::json;

use support::attachment::{PNG, upload};
use support::client::Client;
use support::flow::{create_conversation, queue_next, wait_status};
use support::server::TestServer;
use support::share::share_image;

const MIB: usize = 1024 * 1024;

fn big_png(size: usize) -> Vec<u8> {
    let mut bytes = PNG.to_vec();

    bytes.resize(size, 0);

    bytes
}

async fn send_images(client: &Client, chat: ConversationId, sizes: &[usize]) {
    let command = CommandId::new_v7();
    let mut body = queue_next(command, "look");
    let mut ids = Vec::new();

    for (at, size) in sizes.iter().enumerate() {
        let name = format!("shot{at}.png");

        ids.push(upload(client, chat, &name, "image", "image/png", &big_png(*size)).await);
    }

    body["attachments"] = json!(ids);

    let path = format!("/v1/conversations/{chat}/commands");

    assert_eq!(client.post(&path, &body).await.status, 201);
    wait_status(client, chat, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn share_images_serve_in_export_order_and_stop_at_five_mib_in_total() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_images(&client, chat, &[3 * MIB, 3 * MIB, MIB]).await;

    let (first, bytes) = share_image(&client, chat, 0).await;

    assert_eq!((first, bytes.len()), (200, 3 * MIB));
    assert_eq!(share_image(&client, chat, 1).await.0, 422);
    assert_eq!(share_image(&client, chat, 2).await.0, 200);
    assert_eq!(share_image(&client, chat, 3).await.0, 404);
}
