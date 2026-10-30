#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use serde_json::json;

use markhor_contract::ids::CommandId;
use support::flow::{create_conversation, send, send_new, wait_status};
use support::handoff::{pick, preview, say, start, switch_to, transcript};
use support::rewind::shown;

#[tokio::test]
async fn a_pick_is_refused_while_a_turn_runs_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let running = send_new(&client, chat, "[fake:hang]").await;

    wait_status(&client, chat, running, CommandStatus::Running).await;

    let reply = pick(&client, chat, "codex").await;

    assert_eq!(reply.status, 409);
    assert_eq!(reply.value()["error"], json!("switch_running"));
    assert_eq!(
        reply.value()["message"],
        json!("Wait for the turn to end, or Stop it")
    );
    server.stop();
}

#[tokio::test]
async fn a_pick_made_from_an_old_view_is_refused_as_stale() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;

    let old = shown(&client, chat).await;

    say(&client, chat, "two").await;

    let stale = switch_to(
        &client,
        chat,
        json!({ "harness": "codex", "fresh": false, "last_ordinal": old }),
    )
    .await;

    assert_eq!(stale.status, 409);
    assert_eq!(stale.value()["error"], json!("switch_stale"));
    assert_eq!(pick(&client, chat, "codex").await.status, 200);
    server.stop();
}

#[tokio::test]
async fn a_last_message_too_long_to_hand_over_is_refused_and_nothing_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, &"long ".repeat(15_000)).await;
    pick(&client, chat, "codex").await;

    let seen = preview(&client, chat).await;

    assert_eq!(
        seen["refusal"],
        json!("This chat's last message is too long to hand over; trim it first")
    );

    let refused = send(&client, chat, CommandId::new_v7(), "go on").await;

    assert_eq!(refused.status, 422);
    assert_eq!(refused.value()["error"], json!("handoff_too_long"));
    assert_eq!(transcript(&client, chat).await.len(), 1);
    server.stop();
}

#[tokio::test]
async fn a_compact_command_right_after_a_pick_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;

    let refused = send(&client, chat, CommandId::new_v7(), "/compact").await;

    assert_eq!(refused.status, 400);
    assert_eq!(refused.value()["error"], json!("invalid"));
    server.stop();
}

#[tokio::test]
async fn a_pick_for_an_agent_that_is_not_enabled_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;

    let refused = pick(&client, chat, "pi").await;

    assert_eq!(refused.status, 422);
    assert_eq!(refused.value()["error"], json!("unsupported"));
    server.stop();
}
