#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::attachment::AttachmentStatus;
use zenro_contract::block::BlockKind;
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{AttachmentId, CommandId};

use support::attachment::{PNG, create, get_bytes, new_body, put_chunk, upload};
use support::flow::{create_conversation, page, queue_next, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn an_upload_resumes_from_the_server_offset_and_the_bytes_decide_the_type() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let id = AttachmentId::new_v7();
    let body = new_body(id, "shot.png", "image", "image/jpeg", PNG.len());

    assert_eq!(create(&client, chat, &body).await.status, 200);
    assert_eq!(create(&client, chat, &body).await.status, 200, "idempotent");
    assert_eq!(put_chunk(&client, id, 0, &PNG[..8]).await.status, 200);

    let gap = put_chunk(&client, id, 12, &PNG[12..]).await;

    assert_eq!(gap.status, 400);
    assert!(gap.body.contains("resumes at byte 8"), "{}", gap.body);
    assert_eq!(
        put_chunk(&client, id, 0, &PNG[..8]).await.status,
        200,
        "resend ok"
    );
    assert_eq!(put_chunk(&client, id, 8, &PNG[8..]).await.status, 200);

    let status: AttachmentStatus = client.get(&format!("/v1/attachments/{id}")).await.json();
    let (code, headers, bytes) = get_bytes(&client, &format!("/v1/attachments/{id}/content")).await;

    assert_eq!(status.attachment.mime, "image/png", "sniffed, not claimed");
    assert_eq!(code, 200);
    assert_eq!(bytes, PNG);
    assert!(
        headers.contains("nosniff") && headers.contains("sandbox"),
        "{headers}"
    );
    assert_eq!(
        server
            .anonymous()
            .get(&format!("/v1/attachments/{id}"))
            .await
            .status,
        401
    );
}

#[tokio::test]
async fn bytes_that_are_not_an_image_are_removed_and_files_never_render() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let fake = AttachmentId::new_v7();
    let svg = b"<svg onload='alert(1)'></svg>";

    create(
        &client,
        chat,
        &new_body(fake, "x.png", "image", "image/png", svg.len()),
    )
    .await;

    let refused = put_chunk(&client, fake, 0, svg).await;
    let file = upload(&client, chat, "x.svg", "file", "image/svg+xml", svg).await;
    let (_, headers, _) = get_bytes(&client, &format!("/v1/attachments/{file}/content")).await;

    assert_eq!(refused.status, 400, "{}", refused.body);
    assert_eq!(
        client.get(&format!("/v1/attachments/{fake}")).await.status,
        404
    );
    assert!(headers.contains("application/octet-stream"), "{headers}");
    assert!(headers.contains("attachment; filename"), "{headers}");
}

#[tokio::test]
async fn an_image_only_send_reaches_the_agent_as_a_native_image_with_a_fixed_body() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let image = upload(&client, chat, "shot.png", "image", "image/png", PNG).await;
    let notes = upload(&client, chat, "notes.txt", "file", "text/plain", b"hello").await;
    let command = CommandId::new_v7();
    let mut body = queue_next(command, "");

    body["attachments"] = json!([image, notes]);

    let path = format!("/v1/conversations/{chat}/commands");

    assert_eq!(client.post(&path, &body).await.status, 201);
    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let start = adapter.starts().pop().unwrap();
    let blocks = page(&client, chat).await.blocks;
    let shown = blocks.iter().find_map(|block| match &block.kind {
        BlockKind::UserText { attachments, .. } if block.command_id == Some(command) => {
            Some(attachments.clone())
        }
        _ => None,
    });

    assert_eq!(start.images.len(), 1);
    assert_eq!(std::fs::read(&start.images[0].path).unwrap(), PNG);
    assert!(
        start.text.starts_with("See the attached file(s)."),
        "{}",
        start.text
    );
    assert!(
        start.text.contains("notes.txt\" is saved at:"),
        "{}",
        start.text
    );
    assert_eq!(shown.unwrap().len(), 2, "the block keeps both refs");
}

#[tokio::test]
async fn a_send_conflicts_when_its_files_change_and_refuses_unready_or_reused_files() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let path = format!("/v1/conversations/{chat}/commands");
    let first = upload(&client, chat, "a.png", "image", "image/png", PNG).await;
    let second = upload(&client, chat, "b.png", "image", "image/png", PNG).await;
    let pending = AttachmentId::new_v7();
    let command = CommandId::new_v7();
    let with = |ids: serde_json::Value| {
        let mut body = queue_next(command, "look");

        body["attachments"] = ids;
        body
    };

    create(
        &client,
        chat,
        &new_body(pending, "c.png", "image", "image/png", 64),
    )
    .await;

    assert_eq!(client.post(&path, &with(json!([first]))).await.status, 201);
    assert_eq!(client.post(&path, &with(json!([first]))).await.status, 200);

    let changed = client.post(&path, &with(json!([second]))).await;
    let mut reused = queue_next(CommandId::new_v7(), "again");
    let mut unready = queue_next(CommandId::new_v7(), "wait");

    reused["attachments"] = json!([first]);
    unready["attachments"] = json!([pending]);

    assert_eq!(changed.value()["error"], "command_id_conflict");
    assert!(
        client
            .post(&path, &reused)
            .await
            .body
            .contains("already sent")
    );
    assert!(
        client
            .post(&path, &unready)
            .await
            .body
            .contains("still uploading")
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
