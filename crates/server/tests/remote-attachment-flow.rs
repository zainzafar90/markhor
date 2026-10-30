#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use base64ct::{Base64, Encoding};
use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::attachment::AttachmentStatus;
use markhor_contract::ids::AttachmentId;
use serde_json::json;

use support::attachment::{PNG, create, new_body};
use support::client::Client;
use support::flow::create_conversation;
use support::hub::Hub;
use support::server::TestServer;

const ORIGIN: &str = "https://mac.tail1234.ts.net";

#[tokio::test]
async fn paired_upload_preflight_allows_put_without_granting_unlisted_origins() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start_with(
        dir.path(),
        FakeAdapter::new(Barriers::new()),
        vec![ORIGIN],
        None,
    );
    let client = server.client();
    let path = format!(
        "/v1/attachments/{}/content?offset=0",
        AttachmentId::new_v7()
    );

    for origin in [ORIGIN, "https://unlisted.example"] {
        let reply = client
            .send(
                "OPTIONS",
                &path,
                &[
                    ("Origin", origin),
                    ("Access-Control-Request-Method", "PUT"),
                    (
                        "Access-Control-Request-Headers",
                        "authorization,content-type",
                    ),
                ],
                None,
            )
            .await;

        if origin == ORIGIN {
            assert_eq!(reply.header("access-control-allow-origin"), Some(ORIGIN));
            assert!(
                reply
                    .header("access-control-allow-methods")
                    .unwrap()
                    .split(',')
                    .any(|method| method.trim() == "PUT")
            );
        } else {
            assert_eq!(reply.header("access-control-allow-origin"), None);
        }
    }

    let denied = server
        .anonymous()
        .send("PUT", &path, &[("Origin", ORIGIN)], Some("x"))
        .await;

    assert_eq!(
        denied.status, 401,
        "origin grants never authenticate writes"
    );
}

#[tokio::test]
async fn hub_uploads_resume_and_remove_through_authenticated_attachment_routes() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Hub::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = hub.through("mac");
    let chat = create_conversation(&client).await;
    let id = AttachmentId::new_v7();
    let path = format!("/v1/attachments/{id}");

    assert_eq!(
        create(
            &client,
            chat,
            &new_body(id, "notes.txt", "file", "text/plain", 5)
        )
        .await
        .status,
        200
    );

    let anonymous = Client {
        token: None,
        ..client.clone()
    };
    let first = format!("{path}/content?offset=0");

    assert_eq!(
        anonymous.send("PUT", &first, &[], Some("he")).await.status,
        401
    );
    assert_eq!(
        client.send("PUT", &first, &[], Some("he")).await.status,
        200
    );

    let partial: AttachmentStatus = client.get(&path).await.json();

    assert_eq!(partial.received, 2);
    assert_eq!(
        client
            .send("PUT", &format!("{path}/content?offset=2"), &[], Some("llo"))
            .await
            .status,
        200
    );

    let content = client.get(&format!("{path}/content")).await;

    assert_eq!(content.status, 200);
    assert_eq!(content.body, "hello");
    assert_eq!(
        content.header("content-disposition"),
        Some("attachment; filename=\"notes.txt\"")
    );
    assert_eq!(content.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(
        content.header("content-security-policy"),
        Some("default-src 'none'; sandbox")
    );
    assert_eq!(
        client
            .post(&format!("{path}/remove"), &json!({}))
            .await
            .status,
        200
    );
    assert_eq!(client.get(&path).await.status, 404);
}

#[tokio::test]
async fn hub_thumbnail_preserves_binary_bytes_and_browser_safety_headers() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Hub::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let direct = hub.mac.client();
    let chat = create_conversation(&direct).await;
    let id = AttachmentId::new_v7();
    let mut body = new_body(id, "shot.png", "image", "image/png", PNG.len());

    body["thumbnail"] = json!(Base64::encode_string(PNG));

    assert_eq!(create(&direct, chat, &body).await.status, 200);

    let client = hub.through("mac");
    let url = format!(
        "http://{}{}/v1/attachments/{id}/thumbnail",
        client.addr, client.prefix
    );
    let response = reqwest::Client::new()
        .get(url)
        .bearer_auth(client.token.unwrap())
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "image/png");
    assert_eq!(response.headers()["content-disposition"], "inline");
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    assert_eq!(
        response.headers()["content-security-policy"],
        "default-src 'none'; sandbox"
    );
    assert_eq!(response.bytes().await.unwrap().as_ref(), PNG);
}
