#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::device::PairedDevice;
use serde_json::{Value, json};

use support::client::{Client, HttpReply};
use support::hub::{dir, markhor};
use support::proof::{new_key, now, proof, proof_at};
use support::server::TestServer;
use support::sse::SseStream;

async fn pair(server: &TestServer) -> (PairedDevice, Client) {
    let link = markhor(&[
        "pair",
        "--name",
        "laptop",
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();
    let code = link.split_once("#pair=").unwrap().1.to_owned();
    let reply = server
        .anonymous()
        .post("/v1/pair", &json!({ "code": code }))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let device: PairedDevice = reply.json();
    let client = Client {
        token: Some(device.token.clone()),
        ..server.client()
    };

    (device, client)
}

async fn get_with(client: &Client, path: &str, proof: Option<&str>) -> HttpReply {
    let headers: Vec<(&str, &str)> = proof.map(|value| vec![("DPoP", value)]).unwrap_or_default();

    client.send("GET", path, &headers, None).await
}

fn error_of(reply: &HttpReply) -> Value {
    reply.value()["error"].clone()
}

#[tokio::test]
async fn a_bound_device_needs_a_fresh_proof_from_its_key_on_every_request() {
    let root = tempfile::tempdir().unwrap();
    let server = TestServer::start(root.path(), FakeAdapter::new(Barriers::new()));
    let (laptop, client) = pair(&server).await;
    let (_, phone) = pair(&server).await;
    let token = laptop.token.as_str();
    let key = new_key();
    let list = "/v1/conversations";

    assert_eq!(
        get_with(&client, list, None).await.status,
        200,
        "unbound still works"
    );

    let binding = proof(&key, "GET", list, token);

    assert_eq!(get_with(&client, list, Some(&binding)).await.status, 200);

    let missing = get_with(&client, list, None).await;

    assert_eq!(missing.status, 401);
    assert_eq!(error_of(&missing), "unauthorized");
    assert_eq!(
        get_with(&client, list, Some(&binding)).await.status,
        401,
        "replayed"
    );

    let refusals = [
        proof(&new_key(), "GET", list, token),
        proof(&key, "POST", list, token),
        proof(&key, "GET", "/v1/conversations?archived=true", token),
        proof(&key, "GET", list, &phone.token.clone().unwrap()),
        proof_at(&key, "GET", list, token, now() - 600),
    ];

    for refused in refusals {
        assert_eq!(get_with(&client, list, Some(&refused)).await.status, 401);
    }

    let query = "/v1/conversations?archived=true";

    assert_eq!(
        get_with(&client, query, Some(&proof(&key, "GET", query, token)))
            .await
            .status,
        200
    );
    assert_eq!(
        get_with(&phone, list, None).await.status,
        200,
        "other device unbound"
    );
    assert_eq!(server.client().get(list).await.status, 200, "host token");

    let events = "/v1/events?after=0";
    let signed = proof(&key, "GET", events, token);
    let stream = SseStream::open_headers(&client, events, &[("DPoP", &signed)]).await;

    assert_eq!(stream.status, 200, "proof at connect");
    assert_eq!(SseStream::open(&client, events, None).await.status, 401);

    let data_dir = server.data_dir.clone();

    server.stop();

    let server = TestServer::start(&data_dir, FakeAdapter::new(Barriers::new()));
    let client = Client {
        token: Some(laptop.token.clone()),
        ..server.client()
    };

    assert_eq!(
        get_with(&client, list, None).await.status,
        401,
        "kept after restart"
    );
    assert_eq!(
        get_with(&client, list, Some(&proof(&key, "GET", list, token)))
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn re_pairing_is_the_only_way_to_drop_a_key() {
    let root = tempfile::tempdir().unwrap();
    let server = TestServer::start(root.path(), FakeAdapter::new(Barriers::new()));
    let (laptop, client) = pair(&server).await;
    let list = "/v1/conversations";
    let first = new_key();

    assert_eq!(
        get_with(
            &client,
            list,
            Some(&proof(&first, "GET", list, &laptop.token))
        )
        .await
        .status,
        200
    );
    assert_eq!(
        get_with(
            &client,
            list,
            Some(&proof(&new_key(), "GET", list, &laptop.token))
        )
        .await
        .status,
        401,
        "a second key never replaces the first"
    );

    markhor(&[
        "device",
        "revoke",
        &laptop.device_id,
        "--force",
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();

    let (_, again) = pair(&server).await;

    assert_eq!(get_with(&again, list, None).await.status, 200);
}
