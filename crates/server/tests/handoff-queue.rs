#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::control::resume;
use support::flow::{create_conversation, send_new, wait_status};
use support::handoff::{dividers, pick, say, start, switch_to, transcript};
use support::rewind::shown;

#[tokio::test]
async fn a_message_queued_before_a_pick_runs_on_the_picked_model() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.push_script(
        Script::new()
            .session()
            .text("partial")
            .end(TurnEndStatus::Failed, Some("boom")),
    );
    client
        .post(
            &format!("/v1/conversations/{chat}/settings"),
            &json!({ "default_model": "opus" }),
        )
        .await;

    let failed = send_new(&client, chat, "fails").await;

    wait_status(&client, chat, failed, CommandStatus::Failed).await;

    let queued = send_new(&client, chat, "waits").await;
    let last = shown(&client, chat).await;
    let body =
        json!({ "harness": "claude", "model": "sonnet", "fresh": true, "last_ordinal": last });
    let picked = switch_to(&client, chat, body).await;

    assert_eq!(picked.status, 200, "{}", picked.body);
    assert_eq!(resume(&client, chat).await, 200);
    wait_status(&client, chat, queued, CommandStatus::Completed).await;

    let sent = agents.claude.starts().pop().unwrap();

    assert_eq!(sent.model.as_deref(), Some("sonnet"));
    server.stop();
}

#[tokio::test]
async fn a_message_queued_before_a_switch_runs_on_the_new_agent_with_its_default_model() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.push_script(
        Script::new()
            .session()
            .text("partial")
            .end(TurnEndStatus::Failed, Some("boom")),
    );
    client
        .post(
            &format!("/v1/conversations/{chat}/settings"),
            &json!({ "default_model": "opus" }),
        )
        .await;

    let failed = send_new(&client, chat, "fails").await;

    wait_status(&client, chat, failed, CommandStatus::Failed).await;

    let queued = send_new(&client, chat, "waits").await;

    assert_eq!(pick(&client, chat, "codex").await.status, 200);
    assert_eq!(resume(&client, chat).await, 200);
    wait_status(&client, chat, queued, CommandStatus::Completed).await;

    let sent = agents.codex.starts().pop().unwrap();

    assert_eq!(sent.model, None, "claude's model is not sent to codex");
    assert!(sent.text.contains("User:\nfails"));
    assert!(sent.text.ends_with("\n\nwaits"));
    assert_eq!(dividers(&client, chat).await.len(), 1);
    assert_eq!(
        transcript(&client, chat).await,
        vec![
            "user:fails".to_owned(),
            "switch:codex:Switched".to_owned(),
            "user:waits".to_owned(),
        ]
    );
    server.stop();
}

#[tokio::test]
async fn a_first_turn_that_fails_to_start_keeps_the_pick_and_the_retry_reuses_the_divider() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    agents
        .codex
        .push_script(Script::new().step(markhor_adapter_fake::Step::CrashBeforeOutput));

    let first = send_new(&client, chat, "two").await;

    wait_status(&client, chat, first, CommandStatus::DispatchUnknown).await;
    assert_eq!(resume(&client, chat).await, 200);

    let retry = send_new(&client, chat, "two again").await;

    wait_status(&client, chat, retry, CommandStatus::Completed).await;

    let starts = agents.codex.starts();

    assert_eq!(dividers(&client, chat).await.len(), 1);
    assert!(starts[0].text.contains("User:\none"));
    assert!(starts[1].text.contains("User:\none"));
    assert!(!starts[1].resume);
    server.stop();
}
