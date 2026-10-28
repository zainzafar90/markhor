#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use serde_json::json;
use support::mcp_chats::{child_of, start_with_lead};

#[tokio::test]
async fn a_wait_ends_with_a_refusal_when_its_caller_is_archived() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] hold").await;
    let wait = lead.mcp.call(
        "wait_for_turn",
        json!({ "chat_id": child, "timeout_seconds": 30 }),
    );
    let archive = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        world
            .client
            .post(
                &format!("/v1/conversations/{}/archive", lead.chat),
                &json!({}),
            )
            .await
    };
    let started = Instant::now();
    let (waited, archived) = tokio::join!(wait, archive);

    assert_eq!(archived.status, 200, "{}", archived.body);
    assert!(waited.is_error, "{}", waited.text);
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(!waited.text.contains("hold"), "{}", waited.text);
    world.server.stop();
}
