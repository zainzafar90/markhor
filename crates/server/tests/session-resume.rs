#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::block::{BlockKind, ConversationStatus};
use markhor_contract::command::CommandStatus;

use support::control::{queue_state, resolve};
use support::flow::{create_conversation, page, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn native_session_is_stable_and_resume_starts_after_session_started() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let unknown = send_new(&client, conversation, "no session yet").await;

    wait_status(
        &client,
        conversation,
        unknown,
        CommandStatus::DispatchUnknown,
    )
    .await;
    assert_eq!(resolve(&client, unknown, "cancel").await.0, 200);

    let first = send_new(&client, conversation, "first session").await;

    wait_status(&client, conversation, first, CommandStatus::Completed).await;

    let second = send_new(&client, conversation, "resumed").await;

    wait_status(&client, conversation, second, CommandStatus::Completed).await;

    let starts = adapter.starts();
    let resumes: Vec<bool> = starts.iter().map(|start| start.resume).collect();

    assert_eq!(resumes, vec![false, false, true]);
    assert!(uuid::Uuid::parse_str(&starts[0].native_session_id.0).is_ok());
    /* the crashed attempt's id is spent; the next one then stays stable */
    assert_ne!(starts[0].native_session_id, starts[1].native_session_id);
    assert_eq!(starts[1].native_session_id, starts[2].native_session_id);
    assert!(
        starts.iter().all(|start| start.model.is_none()),
        "default model is the harness default"
    );
}

#[tokio::test]
async fn start_failure_fails_the_command_and_pauses_the_queue() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.fail_next_start("claude binary missing");

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "never starts").await;

    wait_status(&client, conversation, command, CommandStatus::Failed).await;

    let error = page(&client, conversation)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::RunStatus { error, .. } => error,
            _ => None,
        });

    assert!(error.unwrap().contains("claude binary missing"));
    assert_eq!(
        queue_state(&client, conversation).await,
        (ConversationStatus::Paused, Some("run failed".to_owned()))
    );
    assert!(adapter.starts().is_empty());
}

#[tokio::test]
async fn duplicate_adapter_output_does_not_duplicate_history() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .session()
            .tool_call("t1", "Read", "{}")
            .tool_call("t1", "Read", "{}")
            .tool_result("t1", false, "ok")
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "dupes").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let events = support::flow::journal(&client).await;
    let tools = page(&client, conversation)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::Tool { .. }))
        .count();

    assert_eq!(
        support::flow::for_command(&events, "run.started", command),
        1
    );
    assert_eq!(support::flow::for_command(&events, "run.ended", command), 1);
    assert_eq!(tools, 1, "one tool block per tool_id");
}
