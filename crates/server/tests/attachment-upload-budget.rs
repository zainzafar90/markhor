#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{AttachmentId, ConversationId};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use support::attachment::{CHUNK, PNG, create, new_body, put_chunk};
use support::client::Client;
use support::flow::create_conversation;
use support::server::TestServer;

/* 512 MiB across four-MiB chunks */
const IN_FLIGHT: usize = 128;

/* sends the headers of a full chunk and never the body, so its bytes stay held */
async fn start_stalled_chunk(client: &Client, id: AttachmentId) -> TcpStream {
    let token = client.token.clone().unwrap();
    let head = format!(
        "PUT /v1/attachments/{id}/content?offset=0 HTTP/1.1\r\nHost: {}\r\n\
         Authorization: Bearer {token}\r\nContent-Length: {CHUNK}\r\n\r\n",
        client.addr
    );
    let mut stream = TcpStream::connect(client.addr).await.unwrap();

    stream.write_all(head.as_bytes()).await.unwrap();

    stream
}

async fn small_upload(client: &Client, chat: ConversationId) -> AttachmentId {
    let id = AttachmentId::new_v7();
    let body = new_body(id, "a.png", "image", "image/png", PNG.len());
    let created = create(client, chat, &body).await;

    assert_eq!(created.status, 200, "{}", created.body);

    id
}

#[tokio::test]
async fn uploads_past_the_server_wide_budget_wait_then_get_429_and_released_bytes_admit_the_next() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let mut stalled = Vec::new();

    for _ in 0..IN_FLIGHT {
        stalled.push(start_stalled_chunk(&client, AttachmentId::new_v7()).await);
    }

    tokio::time::sleep(Duration::from_millis(500)).await;

    let next = small_upload(&client, chat).await;
    let refused = put_chunk(&client, next, 0, PNG).await;

    assert_eq!(refused.status, 429, "{}", refused.body);
    assert!(refused.body.contains("too many uploads in progress"));
    assert_eq!(refused.header("retry-after"), Some("1"));

    drop(stalled.pop());
    tokio::time::sleep(Duration::from_millis(200)).await;

    let admitted = put_chunk(&client, next, 0, PNG).await;

    assert_eq!(admitted.status, 200, "{}", admitted.body);
}
