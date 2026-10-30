#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::device::PairedDevice;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use support::client::Client;
use support::hub::{dir, markhor};
use support::server::TestServer;
use support::sse::SseStream;

fn as_device(server: &TestServer, token: &str) -> Client {
    Client {
        token: Some(token.to_owned()),
        ..server.client()
    }
}

async fn pair(server: &TestServer) -> (String, PairedDevice) {
    let link = markhor(&[
        "pair",
        "--name",
        "phone",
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

    (code, reply.json())
}

#[tokio::test]
async fn pairing_link_is_used_once_and_never_holds_a_token() {
    let dir_root = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir_root.path(), FakeAdapter::new(Barriers::new()));
    let (code, device) = pair(&server).await;
    let again = server
        .anonymous()
        .post("/v1/pair", &json!({ "code": code }))
        .await;

    assert!(!code.contains(&server.token) && !device.token.contains(&code));
    assert_eq!(again.status, 401, "a used link pairs nothing");
    assert_eq!(
        as_device(&server, &device.token)
            .get("/v1/conversations")
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn revoked_device_is_refused_while_master_and_other_devices_still_work() {
    let root = tempfile::tempdir().unwrap();
    let server = TestServer::start(root.path(), FakeAdapter::new(Barriers::new()));
    let (_, phone) = pair(&server).await;
    let (_, laptop) = pair(&server).await;
    let data_dir = dir(&server.data_dir);

    markhor(&["device", "revoke", &phone.device_id, "--data-dir", data_dir]).unwrap();

    let refused = as_device(&server, &phone.token)
        .get("/v1/conversations")
        .await;

    assert_eq!(refused.status, 401);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::Unauthorized);
    assert_eq!(
        as_device(&server, &laptop.token)
            .get("/v1/conversations")
            .await
            .status,
        200
    );
    assert_eq!(server.client().get("/v1/conversations").await.status, 200);
    assert!(markhor(&["device", "revoke", &phone.device_id, "--data-dir", data_dir]).is_err());
}

#[tokio::test]
async fn revoking_a_device_ends_its_open_event_stream() {
    let root = tempfile::tempdir().unwrap();
    let server = TestServer::start(root.path(), FakeAdapter::new(Barriers::new()));
    let (_, phone) = pair(&server).await;
    let client = as_device(&server, &phone.token);
    let mut stream = SseStream::open(&client, "/v1/events?after=0", None).await;

    assert_eq!(stream.status, 200);

    markhor(&[
        "device",
        "revoke",
        &phone.device_id,
        "--force",
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();

    let started = Instant::now();

    assert!(stream.next(Duration::from_secs(20)).await.is_none());
    assert!(
        started.elapsed() < Duration::from_secs(14),
        "stream ended by the recheck, not a timeout"
    );
}
