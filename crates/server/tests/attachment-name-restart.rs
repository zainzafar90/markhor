#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::attachment::AttachmentStatus;
use markhor_contract::ids::AttachmentId;

use support::attachment::{PNG, create, new_body, put_chunk};
use support::flow::create_conversation;
use support::server::TestServer;

#[tokio::test]
async fn a_half_staged_upload_keeps_its_display_name_across_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let id = AttachmentId::new_v7();
    let body = new_body(id, "Quarterly report.png", "image", "image/png", PNG.len());

    assert_eq!(create(&client, chat, &body).await.status, 200);
    assert_eq!(put_chunk(&client, id, 0, &PNG[..8]).await.status, 200);
    server.stop();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let status: AttachmentStatus = server
        .client()
        .get(&format!("/v1/attachments/{id}"))
        .await
        .json();

    server.stop();

    assert_eq!(status.attachment.name, "Quarterly report.png");
    assert_eq!(status.received, 8);
}
