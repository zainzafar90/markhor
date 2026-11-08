#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::block::{BlockKind, ConversationStatus};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::reconcile::{ReconcileOutcome, RecoveryNote};

use support::control::{queue_state, resolve};
use support::flow::{command_status, create_conversation, page, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn unknown_outcome_pauses_and_cancel_resolves_and_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let unknown = send_new(&client, conversation, "unclear").await;

    wait_status(
        &client,
        conversation,
        unknown,
        CommandStatus::DispatchUnknown,
    )
    .await;

    let next = send_new(&client, conversation, "behind it").await;

    assert_eq!(
        queue_state(&client, conversation).await.0,
        ConversationStatus::NeedsAttention
    );
    assert_eq!(
        resolve(&client, next, "mark_done").await.0,
        400,
        "mark_done needs unknown"
    );
    assert_eq!(resolve(&client, CommandId::new_v7(), "cancel").await.0, 404);
    assert_eq!(resolve(&client, unknown, "cancel").await.0, 200);
    assert_eq!(
        resolve(&client, unknown, "cancel").await.0,
        200,
        "cancel retry is idempotent"
    );
    assert_eq!(resolve(&client, unknown, "mark_done").await.0, 400);
    assert_eq!(
        command_status(&client, conversation, unknown).await,
        CommandStatus::Cancelled
    );

    wait_status(&client, conversation, next, CommandStatus::Completed).await;
    assert_eq!(
        adapter.starts().len(),
        2,
        "the unknown command was never resent"
    );
}

#[tokio::test]
async fn cancel_queued_command_means_it_never_runs() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().delay_ms(200).completed());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let first = send_new(&client, conversation, "first").await;
    let cancelled = send_new(&client, conversation, "never").await;

    assert_eq!(resolve(&client, cancelled, "cancel").await.0, 200);
    wait_status(&client, conversation, first, CommandStatus::Completed).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    assert_eq!(
        command_status(&client, conversation, cancelled).await,
        CommandStatus::Cancelled
    );
    assert!(adapter.starts().iter().all(|start| start.text != "never"));
}

async fn recovery_of(
    client: &support::client::Client,
    conversation: ConversationId,
    command: CommandId,
) -> Option<RecoveryNote> {
    page(client, conversation)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::UserText { recovery, .. } if block.command_id == Some(command) => {
                Some(recovery)
            }
            _ => None,
        })
        .expect("user block for command")
}

#[tokio::test]
async fn cancelling_an_unknown_run_keeps_a_note_that_it_may_have_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let unknown = send_new(&client, conversation, "unclear").await;

    wait_status(
        &client,
        conversation,
        unknown,
        CommandStatus::DispatchUnknown,
    )
    .await;
    assert_eq!(resolve(&client, unknown, "cancel").await.0, 200);

    let note = recovery_of(&client, conversation, unknown).await.unwrap();

    assert_eq!(note.outcome, ReconcileOutcome::Unknown);
    assert!(!note.evidence.is_empty());
}

#[tokio::test]
async fn cancelling_a_queued_command_leaves_no_recovery_note() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().delay_ms(200).completed());

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let first = send_new(&client, conversation, "first").await;
    let queued = send_new(&client, conversation, "never").await;

    assert_eq!(resolve(&client, queued, "cancel").await.0, 200);
    wait_status(&client, conversation, first, CommandStatus::Completed).await;
    assert_eq!(recovery_of(&client, conversation, queued).await, None);
}
