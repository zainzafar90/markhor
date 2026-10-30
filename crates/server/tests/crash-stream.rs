#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script, Step};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;

use support::control::{reached, starts_of};
use support::flow::{
    command_status, create_conversation, for_command, journal, page, send_new, wait_status,
};
use support::server::TestServer;

#[tokio::test]
async fn crash_mid_stream_keeps_output_and_marks_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(
        Script::new()
            .session()
            .text("partial")
            .barrier(Point::MidStream)
            .text(" rest")
            .completed(),
    );
    barriers.arm(Point::MidStream);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "stream").await;

    reached(&barriers, Point::MidStream).await;
    wait_status(&client, conversation, command, CommandStatus::Running).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    assert_eq!(
        command_status(&client, conversation, command).await,
        CommandStatus::DispatchUnknown
    );

    let kept = page(&client, conversation).await.blocks.into_iter().any(
        |block| matches!(block.kind, BlockKind::AssistantText { ref text } if text == "partial"),
    );

    assert!(kept, "streamed output survives the crash");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(starts_of(&adapter, "stream"), 1, "no automatic resend");
    assert_eq!(
        for_command(&journal(&client).await, "run.ended", command),
        0
    );
}

#[tokio::test]
async fn crash_after_ended_before_drain_runs_the_next_once() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(
        Script::new()
            .session()
            .delay_ms(200)
            .text("done")
            .completed(),
    );
    barriers.arm(Point::AfterEnded);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let first = send_new(&client, conversation, "first").await;
    let second = send_new(&client, conversation, "second").await;

    reached(&barriers, Point::AfterEnded).await;
    assert_eq!(
        command_status(&client, conversation, first).await,
        CommandStatus::Completed
    );
    assert_eq!(
        command_status(&client, conversation, second).await,
        CommandStatus::Queued
    );
    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    wait_status(&client, conversation, second, CommandStatus::Completed).await;
    assert_eq!(
        command_status(&client, conversation, first).await,
        CommandStatus::Completed
    );
    assert_eq!(starts_of(&adapter, "first"), 1);
    assert_eq!(starts_of(&adapter, "second"), 1);
}

#[tokio::test]
async fn adapter_crash_mid_output_fails_and_keeps_output() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .text("half")
            .step(Step::CrashMidOutput),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "crashy").await;

    wait_status(&client, conversation, command, CommandStatus::Failed).await;

    let blocks = page(&client, conversation).await.blocks;
    let ended = blocks.iter().find_map(|block| match &block.kind {
        BlockKind::RunStatus { error, .. } => error.clone(),
        _ => None,
    });

    assert_eq!(ended.as_deref(), Some("agent exited mid-turn"));
    assert!(
        blocks.iter().any(
            |block| matches!(&block.kind, BlockKind::AssistantText { text } if text == "half")
        )
    );
}
