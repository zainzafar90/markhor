#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{
    Barriers, FAKE_AFTER_COMPACT, FAKE_WINDOW, FakeAdapter, Script, echo_fill,
};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::context_window::{COMPACT_COMMAND, CompactTrigger, ContextFill};
use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::usage_summary::ChatUsageReply;

use support::client::Client;
use support::flow::{create_conversation, journal, page, send_new, wait_status};
use support::server::TestServer;

async fn run(client: &Client, id: ConversationId, text: &str, until: CommandStatus) -> CommandId {
    let command = send_new(client, id, text).await;

    wait_status(client, id, command, until).await;
    command
}

async fn context(client: &Client, id: ConversationId) -> Option<ContextFill> {
    let reply = client.get(&format!("/v1/conversations/{id}/usage")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    reply.json::<ChatUsageReply>().context
}

async fn compactions(client: &Client, id: ConversationId) -> Vec<(Option<u64>, Option<u64>)> {
    page(client, id)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::Compaction {
                before_tokens,
                after_tokens,
                ..
            } => Some((before_tokens, after_tokens)),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn compacting_resets_the_meter_and_the_divider_keeps_the_last_fill_as_before() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = create_conversation(&client).await;

    assert_eq!(context(&client, id).await, None, "no reading is unknown");

    run(&client, id, "hello", CommandStatus::Completed).await;

    let filled = echo_fill("hello");

    assert_eq!(
        context(&client, id).await,
        Some(ContextFill {
            used_tokens: filled,
            window_tokens: Some(FAKE_WINDOW),
        })
    );

    run(&client, id, COMPACT_COMMAND, CommandStatus::Completed).await;

    assert_eq!(
        compactions(&client, id).await,
        vec![(Some(filled), Some(FAKE_AFTER_COMPACT))]
    );
    assert_eq!(
        context(&client, id).await,
        Some(ContextFill {
            used_tokens: FAKE_AFTER_COMPACT,
            window_tokens: Some(FAKE_WINDOW),
        })
    );
    assert!(adapter.starts()[1].compacts());
}

#[tokio::test]
async fn a_compaction_announces_itself_before_its_boundary_and_the_run_end() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = create_conversation(&client).await;

    run(&client, id, "hello", CommandStatus::Completed).await;
    run(&client, id, COMPACT_COMMAND, CommandStatus::Completed).await;

    let kinds: Vec<&str> = journal(&client)
        .await
        .iter()
        .filter_map(|event| match event.event {
            Event::RunCompacting { trigger } => {
                assert_eq!(trigger, CompactTrigger::Manual);
                Some("compacting")
            }
            Event::RunCompacted(_) => Some("compacted"),
            Event::RunEnded { .. } => Some("ended"),
            _ => None,
        })
        .collect();

    assert_eq!(kinds, ["ended", "compacting", "compacted", "ended"]);
}

#[tokio::test]
async fn compacting_a_chat_without_an_agent_session_fails_before_the_agent_starts() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = create_conversation(&client).await;

    run(&client, id, COMPACT_COMMAND, CommandStatus::Failed).await;

    let failure = page(&client, id)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::RunStatus { error, .. } => error,
            _ => None,
        });

    assert!(adapter.starts().is_empty());
    assert!(failure.unwrap().contains("Nothing to compact"));
}

#[tokio::test]
async fn compact_waits_for_the_running_turn_like_any_queued_message() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .delay_ms(300)
            .text("slow")
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = create_conversation(&client).await;
    let first = send_new(&client, id, "first").await;
    let compact = run(&client, id, COMPACT_COMMAND, CommandStatus::Completed).await;
    let events = journal(&client).await;
    let seq_of = |command: CommandId, wanted: fn(&Event) -> bool| {
        events
            .iter()
            .find(|event| event.command_id == Some(command) && wanted(&event.event))
            .map(|event| event.seq)
            .unwrap()
    };
    let first_ended = seq_of(first, |event| matches!(event, Event::RunEnded { .. }));
    let compact_started = seq_of(compact, |event| matches!(event, Event::RunStarted { .. }));

    assert!(compact_started > first_ended);
}
