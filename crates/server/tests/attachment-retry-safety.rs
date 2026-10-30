#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::AttachmentId;

use support::attachment::{create, get_bytes, new_body, put_chunk};
use support::flow::create_conversation;
use support::recovery::database;
use support::server::TestServer;

#[tokio::test]
async fn concurrent_final_chunk_retries_preserve_the_complete_upload() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let id = AttachmentId::new_v7();
    let bytes = vec![b'x'; 1024 * 1024];
    let body = new_body(id, "notes.txt", "file", "text/plain", bytes.len());

    assert_eq!(create(&client, chat, &body).await.status, 200);
    assert_eq!(put_chunk(&client, id, 0, &bytes[..8]).await.status, 200);

    let replies =
        futures::future::join_all((0..16).map(|_| put_chunk(&client, id, 8, &bytes[8..]))).await;

    for reply in replies {
        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    let (status, _, stored) = get_bytes(&client, &format!("/v1/attachments/{id}/content")).await;

    assert_eq!(status, 200);
    assert_eq!(stored, bytes);
}

#[tokio::test]
async fn recovery_refuses_to_publish_a_file_shorter_than_the_recorded_upload() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let id = AttachmentId::new_v7();
    let body = new_body(id, "notes.txt", "file", "text/plain", 8);

    assert_eq!(create(&client, chat, &body).await.status, 200);
    assert_eq!(put_chunk(&client, id, 0, b"1234").await.status, 200);

    server.stop();
    database(dir.path())
        .execute("UPDATE attachments SET received = size", [])
        .unwrap();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let reply = client.get(&format!("/v1/attachments/{id}")).await;

    assert_eq!(reply.status, 503, "{}", reply.body);
    assert!(reply.body.contains("persistence_failed"), "{}", reply.body);
    assert!(!dir.path().join("attachments").join(id.to_string()).exists());
}
