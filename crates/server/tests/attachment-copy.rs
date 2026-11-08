#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::attachment::{AttachmentStatus, UploadState};
use markhor_contract::ids::{AttachmentId, CommandId};
use serde_json::json;

use support::attachment::{PNG, create, get_bytes, new_body, upload};
use support::flow::{create_conversation, queue_next};
use support::server::TestServer;

#[tokio::test]
async fn a_sent_file_copies_into_a_fresh_one_that_a_resend_can_claim() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let path = format!("/v1/conversations/{chat}/commands");
    let sent = upload(&client, chat, "a.png", "image", "image/png", PNG).await;
    let mut first = queue_next(CommandId::new_v7(), "look");

    first["attachments"] = json!([sent]);

    assert_eq!(client.post(&path, &first).await.status, 201);

    let reply = client
        .post(&format!("/v1/attachments/{sent}/copy"), &json!({}))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let copy: AttachmentStatus = reply.json();
    let id = copy.attachment.attachment_id;
    let (code, _, bytes) = get_bytes(&client, &format!("/v1/attachments/{id}/content")).await;
    let mut again = queue_next(CommandId::new_v7(), "look again");

    again["attachments"] = json!([id]);

    assert_ne!(id, sent);
    assert_eq!(copy.state, UploadState::Ready);
    assert_eq!(copy.attachment.name, "a.png");
    assert_eq!((code, bytes.as_slice()), (200, PNG));
    assert_eq!(client.post(&path, &again).await.status, 201);
}

#[tokio::test]
async fn an_unfinished_or_unknown_file_cannot_be_copied() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let pending = AttachmentId::new_v7();

    create(
        &client,
        chat,
        &new_body(pending, "c.png", "image", "image/png", 64),
    )
    .await;

    let unfinished = client
        .post(&format!("/v1/attachments/{pending}/copy"), &json!({}))
        .await;
    let unknown = client
        .post(
            &format!("/v1/attachments/{}/copy", AttachmentId::new_v7()),
            &json!({}),
        )
        .await;

    assert_eq!(unfinished.status, 400, "{}", unfinished.body);
    assert_eq!(unknown.status, 404, "{}", unknown.body);
}
