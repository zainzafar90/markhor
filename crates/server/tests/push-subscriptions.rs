#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use base64ct::{Base64UrlUnpadded, Encoding};
use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::{Value, json};

use support::client::Client;
use support::recovery::database;
use support::server::TestServer;

const P256DH: &str =
    "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4";

fn start(dir: &Path) -> TestServer {
    TestServer::start(dir, FakeAdapter::new(Barriers::new()))
}

fn subscription(endpoint: &str, auth: &str) -> Value {
    json!({ "endpoint": endpoint, "keys": { "p256dh": P256DH, "auth": auth } })
}

async fn subscribe(client: &Client, endpoint: &str, auth: &str) -> String {
    let reply = client
        .post("/v1/push/subscriptions", &subscription(endpoint, auth))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    reply.value()["subscription_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn public_key(client: &Client) -> String {
    let reply = client.get("/v1/push/key").await;

    assert_eq!(reply.status, 200);
    reply.value()["public_key"].as_str().unwrap().to_owned()
}

fn stored(dir: &Path) -> i64 {
    database(dir)
        .query_row("SELECT COUNT(*) FROM push_subscriptions", [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[tokio::test]
async fn the_public_key_is_an_uncompressed_p256_point_that_survives_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let first = public_key(&server.client()).await;

    assert_eq!(server.anonymous().get("/v1/push/key").await.status, 401);
    server.stop();

    let server = start(dir.path());
    let decoded = Base64UrlUnpadded::decode_vec(&first).unwrap();

    assert_eq!(public_key(&server.client()).await, first);
    assert_eq!((decoded.len(), decoded[0]), (65, 4));
    server.stop();
}

#[tokio::test]
async fn a_device_subscribes_once_per_endpoint_and_can_unsubscribe() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let endpoint = "https://web.push.apple.com/QGx";
    let id = subscribe(&client, endpoint, "BTBZMqHH6r4Tts7J_aSIgg").await;
    let again = subscribe(&client, endpoint, "AAAAAAAAAAAAAAAAAAAAAA").await;
    let presence = json!({ "subscription_id": id, "conversation_id": null });

    assert_eq!(id, again);
    assert_eq!(stored(dir.path()), 1);
    assert_eq!(
        client.post("/v1/push/presence", &presence).await.status,
        200
    );

    let remove = format!("/v1/push/subscriptions/{id}/remove");

    assert_eq!(client.post(&remove, &json!({})).await.status, 200);
    assert_eq!(client.post(&remove, &json!({})).await.status, 200);
    assert_eq!(stored(dir.path()), 0);
    server.stop();
}

#[tokio::test]
async fn a_subscription_that_is_not_https_or_has_bad_keys_is_refused_and_stores_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let bad = [
        subscription("http://push.test/x", "BTBZMqHH6r4Tts7J_aSIgg"),
        subscription("https://push.test/x", "short"),
        json!({ "endpoint": "https://push.test/x", "keys": { "p256dh": "AAAA", "auth": "BTBZMqHH6r4Tts7J_aSIgg" } }),
        json!({ "endpoint": "https://push.test/x" }),
    ];

    for body in bad {
        let reply = client.post("/v1/push/subscriptions", &body).await;

        assert_eq!(reply.status, 400, "{body}");
    }

    assert_eq!(stored(dir.path()), 0);
    server.stop();
}

#[tokio::test]
async fn a_new_push_key_drops_subscriptions_made_for_the_old_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let old = public_key(&server.client()).await;

    subscribe(
        &server.client(),
        "https://push.test/a",
        "BTBZMqHH6r4Tts7J_aSIgg",
    )
    .await;
    server.stop();
    std::fs::remove_file(dir.path().join("push-vapid-key")).unwrap();

    let server = start(dir.path());

    assert_ne!(public_key(&server.client()).await, old);
    assert_eq!(stored(dir.path()), 0);
    server.stop();
}

#[tokio::test]
async fn a_presence_report_may_name_its_window_and_old_reports_still_parse() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let id = subscribe(
        &client,
        "https://web.push.apple.com/QGx",
        "BTBZMqHH6r4Tts7J_aSIgg",
    )
    .await;
    let window = "01920000-0000-7000-8000-00000000d001";
    let named = json!({ "subscription_id": id, "conversation_id": null, "window_id": window });
    let bad = json!({ "subscription_id": id, "conversation_id": null, "window_id": "../x" });

    assert_eq!(client.post("/v1/push/presence", &named).await.status, 200);
    assert_eq!(client.post("/v1/push/presence", &bad).await.status, 400);
    server.stop();
}
