#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, COMPACT_FAILS_DIRECTIVE, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::context_window::CompactTrigger;
use markhor_contract::event::Event;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::run_end::NoticeKind;
use serde_json::json;

use support::client::Client;
use support::flow::{journal, page, queue_next, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn claude_server(dir: &Path) -> TestServer {
    let fake = FakeAdapter::new(Barriers::new());

    TestServer::start_harnesses(dir, vec![(Harness::Claude, fake)])
}

async fn claude_chat(client: &Client) -> ConversationId {
    let id = ConversationId::new_v7();
    let reply = client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": id, "harness": "claude" }),
        )
        .await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

/* a big chat that last ran long ago */
fn make_idle(dir: &Path, conversation: ConversationId) {
    database(dir)
        .execute(
            "UPDATE conversations SET last_model_at = '2020-01-01T00:00:00Z',
                 context_tokens = 250000 WHERE conversation_id = ?1",
            [conversation.to_string()],
        )
        .unwrap();
}

async fn first_run(client: &Client, id: ConversationId) {
    let first = send_new(client, id, "hello").await;

    wait_status(client, id, first, CommandStatus::Completed).await;
}

async fn kinds(client: &Client) -> Vec<String> {
    journal(client)
        .await
        .into_iter()
        .filter_map(|event| match event.event {
            Event::RunCompacting { trigger } => Some(format!("compacting:{}", trigger.as_str())),
            Event::RunCompacted(done) => Some(format!(
                "compacted:{}",
                done.trigger.map_or("-", |t| t.as_str())
            )),
            Event::RunNotice {
                kind: NoticeKind::CompactionFailed,
                ..
            } => Some("failed-notice".to_owned()),
            _ => None,
        })
        .collect()
}

async fn replies(client: &Client, id: ConversationId) -> Vec<String> {
    page(client, id)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::AssistantText { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn an_idle_big_claude_chat_compacts_first_then_sends() {
    let dir = tempfile::tempdir().unwrap();
    let server = claude_server(dir.path());
    let client = server.client();
    let id = claude_chat(&client).await;

    first_run(&client, id).await;
    make_idle(dir.path(), id);

    let second = send_new(&client, id, "after the break").await;

    wait_status(&client, id, second, CommandStatus::Completed).await;

    assert_eq!(kinds(&client).await, ["compacting:idle", "compacted:idle"]);
    assert_eq!(
        replies(&client, id).await.first().unwrap(),
        "Echo: after the break"
    );

    let divider = page(&client, id)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::Compaction { trigger, .. } => trigger,
            _ => None,
        });

    assert_eq!(divider, Some(CompactTrigger::Idle));
}

#[tokio::test]
async fn a_failed_compaction_still_sends_the_message() {
    let dir = tempfile::tempdir().unwrap();
    let server = claude_server(dir.path());
    let client = server.client();
    let id = claude_chat(&client).await;

    first_run(&client, id).await;
    make_idle(dir.path(), id);

    let text = format!("go on {COMPACT_FAILS_DIRECTIVE}");
    let second = send_new(&client, id, &text).await;

    wait_status(&client, id, second, CommandStatus::Completed).await;

    assert_eq!(kinds(&client).await, ["compacting:idle", "failed-notice"]);
    assert!(
        replies(&client, id)
            .await
            .first()
            .unwrap()
            .starts_with("Echo: go on")
    );
}

#[tokio::test]
async fn never_a_recent_chat_and_a_skipped_send_go_straight_through() {
    let dir = tempfile::tempdir().unwrap();
    let server = claude_server(dir.path());
    let client = server.client();
    let id = claude_chat(&client).await;

    first_run(&client, id).await;

    let recent = send_new(&client, id, "no break").await;

    wait_status(&client, id, recent, CommandStatus::Completed).await;
    make_idle(dir.path(), id);

    let skip = CommandId::new_v7();
    let mut body = queue_next(skip, "send as is");

    body["skip_idle_compaction"] = json!(true);

    let path = format!("/v1/conversations/{id}/commands");
    let reply = client.post(&path, &body).await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    wait_status(&client, id, skip, CommandStatus::Completed).await;

    let set = client
        .post("/v1/settings/idle-compaction", &json!({ "mode": "never" }))
        .await;

    assert_eq!(set.status, 200, "{}", set.body);
    make_idle(dir.path(), id);

    let off = send_new(&client, id, "mode is off").await;

    wait_status(&client, id, off, CommandStatus::Completed).await;

    assert!(kinds(&client).await.is_empty());
}

#[tokio::test]
async fn the_setting_defaults_to_on_return_and_reads_back() {
    let dir = tempfile::tempdir().unwrap();
    let server = claude_server(dir.path());
    let client = server.client();
    let read = client.get("/v1/settings/idle-compaction").await;

    assert_eq!(read.status, 200, "{}", read.body);
    assert!(read.body.contains("\"on_return\""));

    let bad = client
        .post("/v1/settings/idle-compaction", &json!({ "mode": "off" }))
        .await;

    assert_eq!(bad.status, 400, "{}", bad.body);
}
