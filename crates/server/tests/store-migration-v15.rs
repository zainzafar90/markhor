#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::warm::{WarmCap, WarmChatsReply};
use markhor_server::SCHEMA_VERSION;
use serde_json::json;

use support::flow::create_conversation;
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

const WARM: &str = "/v1/settings/warm-chats";

#[tokio::test]
async fn a_v14_server_upgrades_to_warm_chats_on_with_a_cap_of_two() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let off = json!({ "enabled": false, "cap": "five" });

    create_conversation(&client).await;
    assert_eq!(client.post(WARM, &off).await.status, 200);
    server.stop();
    undo_to(&database(dir.path()), 14);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let reply: WarmChatsReply = server.client().get(WARM).await.json();
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!((reply.enabled, reply.cap), (true, WarmCap::Two));
    assert!(reply.warm.is_empty());
    assert_eq!(version, SCHEMA_VERSION);
}
