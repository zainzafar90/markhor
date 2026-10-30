#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::block::ConversationStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::control::{queue_state, resolve};
use support::flow::{command_status, create_conversation, send_new, wait_status};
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
