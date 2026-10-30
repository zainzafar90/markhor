#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{AttachmentId, CommandId};
use serde_json::json;

use support::attachment::PNG;
use support::attachment::{create, new_body, upload};
use support::flow::{create_conversation, head, queue_next};
use support::recovery::database;
use support::server::TestServer;

#[tokio::test]
async fn a_modified_client_cannot_exceed_the_file_or_message_limits() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let huge = new_body(
        AttachmentId::new_v7(),
        "big.png",
        "image",
        "image/png",
        11 << 20,
    );
    let heic = new_body(AttachmentId::new_v7(), "a.heic", "image", "image/heic", 10);
    let bytes = vec![b'x'; 20 << 20];
    let ids: Vec<AttachmentId> = three_big_files(&client, chat, &bytes).await;
    let before = head(&client).await;
    let mut body = queue_next(CommandId::new_v7(), "three big files");

    body["attachments"] = json!(ids);

    let over = client
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await;
    let many: Vec<AttachmentId> = (0..21).map(|_| AttachmentId::new_v7()).collect();
    let mut crowded = queue_next(CommandId::new_v7(), "many");

    crowded["attachments"] = json!(many);

    assert_eq!(create(&client, chat, &huge).await.status, 400);
    assert_eq!(create(&client, chat, &heic).await.status, 400);
    assert_eq!(over.status, 400, "{}", over.body);
    assert!(over.body.contains("50 MiB"), "{}", over.body);
    assert!(
        client
            .post(&format!("/v1/conversations/{chat}/commands"), &crowded)
            .await
            .body
            .contains("at most 20")
    );
    assert_eq!(head(&client).await, before, "nothing journaled");
}

async fn three_big_files(
    client: &support::client::Client,
    chat: markhor_contract::ids::ConversationId,
    bytes: &[u8],
) -> Vec<AttachmentId> {
    let mut ids = Vec::new();

    for index in 0..3 {
        ids.push(
            upload(
                client,
                chat,
                &format!("f{index}.bin"),
                "file",
                "application/zip",
                bytes,
            )
            .await,
        );
    }

    ids
}

#[tokio::test]
async fn abandoned_and_unsent_uploads_are_swept_when_the_server_starts() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let partial = AttachmentId::new_v7();
    let finished = upload(
        &client,
        chat,
        "done.png",
        "image",
        "image/png",
        support::attachment::PNG,
    )
    .await;

    create(
        &client,
        chat,
        &new_body(partial, "half.png", "image", "image/png", 99),
    )
    .await;
    server.stop();
    database(dir.path())
        .execute_batch("UPDATE attachments SET updated_at = '2000-01-01T00:00:00.000Z'")
        .unwrap();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);

    while client
        .get(&format!("/v1/attachments/{finished}"))
        .await
        .status
        != 404
    {
        assert!(
            std::time::Instant::now() < deadline,
            "unsent upload never swept"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    assert_eq!(
        client
            .get(&format!("/v1/attachments/{partial}"))
            .await
            .status,
        404
    );
    assert!(
        !dir.path()
            .join("attachments")
            .join(finished.to_string())
            .exists()
    );
}

#[tokio::test]
async fn removing_an_unsent_upload_deletes_it_but_a_sent_one_stays() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let tile = upload(&client, chat, "a.png", "image", "image/png", PNG).await;
    let sent = upload(&client, chat, "b.png", "image", "image/png", PNG).await;
    let mut body = queue_next(CommandId::new_v7(), "with b");

    body["attachments"] = json!([sent]);
    client
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await;

    let removed = client
        .post(&format!("/v1/attachments/{tile}/remove"), &json!({}))
        .await;
    let kept = client
        .post(&format!("/v1/attachments/{sent}/remove"), &json!({}))
        .await;

    assert_eq!(removed.status, 200);
    assert_eq!(
        client.get(&format!("/v1/attachments/{tile}")).await.status,
        404
    );
    assert!(
        !dir.path()
            .join("attachments")
            .join(tile.to_string())
            .exists()
    );
    assert_eq!(kept.status, 400, "{}", kept.body);
    assert_eq!(
        client.get(&format!("/v1/attachments/{sent}")).await.status,
        200
    );
}
