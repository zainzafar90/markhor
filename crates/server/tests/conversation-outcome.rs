#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter, HANG_DIRECTIVE, QUESTION_DIRECTIVE, Script};
use zenro_contract::adapter::TurnEndStatus;
use zenro_contract::block::{AttentionKind, ConversationList, ConversationSummary};
use zenro_contract::command::CommandStatus;
use zenro_contract::conversation_outcome::{LastRunOutcome, PendingAsk};
use zenro_contract::event::RunEndStatus;
use zenro_contract::ids::{CommandId, ConversationId};

use support::approval::{ask, decide, wait_approval};
use support::binary::zenro_cli;
use support::client::Client;
use support::flow::{create_conversation, send_new, wait_status};
use support::question::wait_question;
use support::server::TestServer;

async fn summary(client: &Client, id: ConversationId) -> ConversationSummary {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .into_iter()
        .find(|item| item.conversation_id == id)
        .unwrap()
}

async fn outcome(client: &Client, id: ConversationId) -> Option<LastRunOutcome> {
    summary(client, id).await.last_run_outcome
}

async fn failed_chat(client: &Client, adapter: &FakeAdapter, error: &str) -> ConversationId {
    let id = create_conversation(client).await;

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some(error)),
    );

    let command = send_new(client, id, "break").await;

    wait_status(client, id, command, CommandStatus::Failed).await;

    id
}

async fn interrupted_chat(client: &Client, adapter: &FakeAdapter) -> ConversationId {
    let id = create_conversation(client).await;
    let running = send_new(client, id, &format!("{HANG_DIRECTIVE} stop me")).await;

    wait_status(client, id, running, CommandStatus::Running).await;

    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": adapter.starts().last().unwrap().run_id,
    });

    client
        .post(&format!("/v1/conversations/{id}/commands"), &interrupt)
        .await;
    wait_status(client, id, running, CommandStatus::Interrupted).await;

    id
}

async fn completed_chat(client: &Client) -> ConversationId {
    let id = create_conversation(client).await;
    let command = send_new(client, id, "hello").await;

    wait_status(client, id, command, CommandStatus::Completed).await;

    id
}

async fn rebuild(dir: &Path) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), dir.as_ref()];

    assert!(zenro_cli(&args).await.status.success());
}

#[tokio::test]
async fn every_run_end_shows_as_the_chats_last_outcome() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let failed = failed_chat(&client, &adapter, "2 of 48 tests failed").await;
    let interrupted = interrupted_chat(&client, &adapter).await;
    let completed = completed_chat(&client).await;
    let fresh = create_conversation(&client).await;
    let expected = [
        (
            failed,
            Some((RunEndStatus::Failed, Some("2 of 48 tests failed"))),
        ),
        (interrupted, Some((RunEndStatus::Interrupted, None))),
        (completed, Some((RunEndStatus::Completed, None))),
        (fresh, None),
    ];

    for (id, want) in expected {
        let got = outcome(&client, id).await.map(|o| (o.status, o.reason));

        assert_eq!(got, want.map(|(s, r)| (s, r.map(str::to_owned))), "{id}");
    }

    server.stop();

    let server = TestServer::start(dir.path(), adapter.clone());
    let before = summary(&server.client(), failed).await;

    server.stop();
    rebuild(dir.path()).await;

    let server = TestServer::start(dir.path(), adapter);
    let after = summary(&server.client(), failed).await;

    assert_eq!(after.last_run_outcome, before.last_run_outcome);
    assert_eq!(
        after.last_run_outcome.map(|o| o.status),
        Some(RunEndStatus::Failed)
    );
}

#[tokio::test]
async fn a_pending_approval_or_question_is_named_in_the_summary() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let done = Script::new().completed();

    adapter.push_script(
        Script::new()
            .session()
            .approval(ask("a1"), done.clone(), done),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let approving = create_conversation(&client).await;
    let command = send_new(&client, approving, "needs a yes").await;
    let approval_id = wait_approval(&client, approving).await;
    let waiting = summary(&client, approving).await;

    assert_eq!(waiting.attention, Some(AttentionKind::Approval));
    assert_eq!(
        waiting.pending_ask,
        Some(PendingAsk::Approval {
            approval_id,
            summary: "touch zenro-approval-test".to_owned()
        })
    );

    assert_eq!(decide(&client, approval_id, "allow").await.status, 200);
    wait_status(&client, approving, command, CommandStatus::Completed).await;
    assert_eq!(summary(&client, approving).await.pending_ask, None);

    let asking = create_conversation(&client).await;

    send_new(&client, asking, &format!("{QUESTION_DIRECTIVE} pick one")).await;

    let question_id = wait_question(&client, asking).await;
    let waiting = summary(&client, asking).await;

    assert_eq!(waiting.attention, Some(AttentionKind::Question));
    assert!(matches!(
        waiting.pending_ask,
        Some(PendingAsk::Question { question_id: id, ref summary }) if id == question_id && !summary.is_empty()
    ));
}
