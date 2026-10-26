#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use serde_json::json;
use support::mcp_chats::*;

#[tokio::test]
async fn a_wait_ends_when_the_child_is_stopped_without_polling_a_timer() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] hold").await;
    let waiting = {
        let (child, mcp) = (child.clone(), lead.mcp.clone());

        tokio::spawn(async move {
            mcp.ok(
                "wait_for_turn",
                json!({ "chat_id": child, "timeout_seconds": 60 }),
            )
            .await
        })
    };
    let started = Instant::now();

    tokio::time::sleep(Duration::from_millis(300)).await;
    lead.mcp.ok("stop_chat", json!({ "chat_id": child })).await;

    let done = waiting.await.unwrap();

    assert_eq!(done["status"], "interrupted");
    assert!(started.elapsed() < Duration::from_secs(10));
    world.server.stop();
}

#[tokio::test]
async fn a_wait_that_runs_out_says_timed_out_and_leaves_the_child_alone() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] hold").await;
    let waited = lead
        .mcp
        .ok(
            "wait_for_turn",
            json!({ "chat_id": child, "timeout_seconds": 1 }),
        )
        .await;
    let row = summary(&world, &child).await;

    assert_eq!(waited["status"], "timed_out");
    assert_eq!(row["status"], "running");
    world.server.stop();
}

#[tokio::test]
async fn a_child_that_waits_on_an_approval_returns_at_once_as_waiting_for_a_person() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:approval] needs a person").await;
    let started = Instant::now();
    let waited = lead
        .mcp
        .ok(
            "wait_for_turn",
            json!({ "chat_id": child, "timeout_seconds": 60 }),
        )
        .await;

    assert_eq!(waited["status"], "waiting_for_person");
    assert!(started.elapsed() < Duration::from_secs(10));
    world.server.stop();
}
