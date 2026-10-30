#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::device::PairedDevice;
use serde_json::json;

use support::client::Client;
use support::hub::{dir, markhor};
use support::recovery::database;
use support::server::TestServer;

const P256DH: &str =
    "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4";

async fn paired(server: &TestServer) -> PairedDevice {
    let link = markhor(&[
        "pair",
        "--name",
        "phone",
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();
    let code = link.split_once("#pair=").unwrap().1;

    server
        .anonymous()
        .post("/v1/pair", &json!({ "code": code }))
        .await
        .json()
}

#[tokio::test]
async fn revoking_a_device_removes_only_its_push_subscription() {
    let dir_root = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir_root.path(), FakeAdapter::new(Barriers::new()));
    let phone = paired(&server).await;
    let client = Client {
        token: Some(phone.token),
        ..server.client()
    };

    for (client, endpoint) in [(&client, "phone"), (&server.client(), "master")] {
        let body = json!({ "endpoint": format!("https://push.test/{endpoint}"),
            "keys": { "p256dh": P256DH, "auth": "BTBZMqHH6r4Tts7J_aSIgg" } });

        assert_eq!(
            client.post("/v1/push/subscriptions", &body).await.status,
            200
        );
    }

    markhor(&[
        "device",
        "revoke",
        &phone.device_id,
        "--force",
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();

    let conn = database(&server.data_dir);
    let mut statement = conn
        .prepare("SELECT endpoint FROM push_subscriptions ORDER BY endpoint")
        .unwrap();
    let endpoints: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(endpoints, ["https://push.test/master"]);
}
