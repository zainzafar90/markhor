use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::device::{DeviceList, PairedDevice, PairingLink};
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use super::client::{Client, HttpReply};
use super::hub::{dir, markhor};
use super::server::TestServer;

pub fn start() -> (tempfile::TempDir, TestServer) {
    let root = tempfile::tempdir().unwrap();
    let server = TestServer::start(root.path(), FakeAdapter::new(Barriers::new()));

    (root, server)
}

pub fn as_device(server: &TestServer, token: &str) -> Client {
    Client {
        token: Some(token.to_owned()),
        ..server.client()
    }
}

pub async fn claim(server: &TestServer, code: &str, agent: &str) -> PairedDevice {
    let body = json!({ "code": code }).to_string();
    let reply = server
        .anonymous()
        .send("POST", "/v1/pair", &[("User-Agent", agent)], Some(&body))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

/* paired from the machine with markhor pair: an owner */
pub async fn owner_device(server: &TestServer, name: &str) -> PairedDevice {
    let link = markhor(&["pair", "--name", name, "--data-dir", dir(&server.data_dir)]).unwrap();

    claim(server, link.split_once("#pair=").unwrap().1, "").await
}

/* paired from an owner's link over HTTP: not an owner */
pub async fn guest_device(server: &TestServer, by: &Client, agent: &str) -> PairedDevice {
    let reply = by
        .post("/v1/devices/pairing-links", &json!({ "name": "guest" }))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    claim(server, &reply.json::<PairingLink>().code, agent).await
}

pub fn error_of(reply: &HttpReply) -> ErrorCode {
    reply.json::<ErrorReply>().error
}

pub async fn devices(client: &Client) -> DeviceList {
    let reply = client.get("/v1/devices").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}
