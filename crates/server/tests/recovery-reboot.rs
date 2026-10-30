#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, RECONCILE_ENV};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::reconcile::ReconcileOutcome;

use support::binary::{spawn_markhor, spawn_markhor_with};
use support::control::resolve;
use support::flow::{command_status, create_conversation, page, send_new, wait_status};
use support::recovery::{
    RECOVERED_PAUSE, crash_and_reconcile, hanging_prompt, paused_reason, reconciled,
    starts_in_journal,
};
use support::server::TestServer;

const SETTLE: Duration = Duration::from_millis(300);

#[tokio::test]
async fn a_kill_9_mid_reconcile_is_reconciled_once_on_the_next_boot() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = spawn_markhor(dir.path()).await;
    let conversation = create_conversation(&first.client).await;
    let command = send_new(&first.client, conversation, &hanging_prompt("hang", false)).await;

    wait_status(&first.client, conversation, command, CommandStatus::Running).await;
    first.child.kill().await.unwrap();

    let mut second = spawn_markhor(dir.path()).await;

    wait_status(
        &second.client,
        conversation,
        command,
        CommandStatus::DispatchUnknown,
    )
    .await;
    assert!(reconciled(&second.client).await.is_empty(), "still asking");
    second.child.kill().await.unwrap();

    let answer: &Path = "completed:Recovered answer".as_ref();
    let third = spawn_markhor_with(
        dir.path(),
        &["--harness", "fake"],
        &[(RECONCILE_ENV, answer)],
    )
    .await;
    let client = &third.client;

    wait_status(client, conversation, command, CommandStatus::Completed).await;
    tokio::time::sleep(SETTLE).await;

    let answers = reconciled(client).await;

    assert_eq!(answers.len(), 1, "{answers:?}");
    assert_eq!(answers[0]["outcome"], "completed");
    assert_eq!(starts_in_journal(client).await, 1, "nothing re-sent");
    assert_eq!(
        paused_reason(client, conversation).await.as_deref(),
        Some(RECOVERED_PAUSE)
    );

    let note = page(client, conversation)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::UserText { recovery, .. } => recovery,
            _ => None,
        });

    assert_eq!(
        note.map(|note| note.outcome),
        Some(ReconcileOutcome::Completed)
    );
}

#[tokio::test]
async fn an_unknown_answer_is_not_asked_again() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let conversation = create_conversation(&server.client()).await;
    let server = crash_and_reconcile(server, adapter.clone(), conversation, "unknown").await;

    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());

    tokio::time::sleep(SETTLE).await;
    assert_eq!(reconciled(&server.client()).await.len(), 1);
    assert_eq!(adapter.reconciles().len(), 1);
}

#[tokio::test]
async fn a_run_the_user_resolved_is_not_asked() {
    let dir = tempfile::tempdir().unwrap();
    let fake = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), fake.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &hanging_prompt("completed", false)).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    server.crash();

    let codex = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Codex, codex)]);

    assert_eq!(resolve(&server.client(), command, "mark_done").await.0, 200);
    server.crash();

    let server = TestServer::start(dir.path(), fake.clone());
    let client = server.client();

    tokio::time::sleep(SETTLE).await;
    assert!(reconciled(&client).await.is_empty());
    assert!(fake.reconciles().is_empty());
    assert_eq!(
        command_status(&client, conversation, command).await,
        CommandStatus::Completed
    );
}
