#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_contract::ids::ConversationId;
use markhor_contract::write::ConversationCreatedReply;
use serde_json::json;

use support::acp::AcpWorld;
use support::binary::{markhor_cli, spawn_markhor_with};

#[tokio::test]
async fn a_create_whose_reply_was_lost_replays_after_its_agent_was_removed() {
    let mut world = AcpWorld::start(json!({})).await;
    let id = ConversationId::new_v7();
    let body = json!({
        "conversation_id": id, "harness": "acp", "acp_agent": "hermes",
        "cwd": world.work.to_str().unwrap(),
    });
    let first = world.client().post("/v1/conversations", &body).await;

    assert_eq!(first.status, 201, "{}", first.body);

    world.server.child.kill().await.unwrap();

    let removed = markhor_cli(&[
        OsStr::new("acp"),
        OsStr::new("remove"),
        OsStr::new("hermes"),
        OsStr::new("--data-dir"),
        world.data.path().as_os_str(),
    ])
    .await;

    assert!(removed.status.success());

    let restarted = spawn_markhor_with(world.data.path(), &["--harness", "fake"], &[]).await;
    let again = restarted.client.post("/v1/conversations", &body).await;

    assert!(again.status < 300, "{} {}", again.status, again.body);

    let reply: ConversationCreatedReply = again.json();

    assert!(reply.replayed);
    assert_eq!(reply.conversation_id, id);
}
