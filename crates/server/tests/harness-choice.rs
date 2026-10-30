#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, NativeSessionId};
use markhor_contract::reply::{AcceptedReply, EnvironmentInfo, ErrorCode, ErrorReply};
use markhor_contract::write::ConversationCreatedReply;
use serde_json::json;

use support::client::{Client, HttpReply};
use support::flow::{send, send_new, wait_status};
use support::server::TestServer;

async fn create(client: &Client, id: ConversationId, harness: Option<&str>) -> HttpReply {
    client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": id, "harness": harness }),
        )
        .await
}

#[tokio::test]
async fn each_conversation_runs_on_its_own_harness() {
    let dir = tempfile::tempdir().unwrap();
    let claude = FakeAdapter::new(Barriers::new());
    let fake = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(
        dir.path(),
        vec![
            (Harness::Claude, claude.clone()),
            (Harness::Fake, fake.clone()),
        ],
    );
    let client = server.client();
    let environment: EnvironmentInfo = client.get("/v1/environment").await.json();

    assert_eq!(environment.harnesses, vec![Harness::Claude, Harness::Fake]);

    let by_default = ConversationId::new_v7();
    let chosen = ConversationId::new_v7();
    let default_reply: ConversationCreatedReply = create(&client, by_default, None).await.json();
    let chosen_reply: ConversationCreatedReply = create(&client, chosen, Some("fake")).await.json();

    assert_eq!(default_reply.harness, Harness::Claude);
    assert_eq!(chosen_reply.harness, Harness::Fake);

    let first = send_new(&client, by_default, "to claude").await;
    let second = send(&client, chosen, CommandId::new_v7(), "to fake").await;
    let second: AcceptedReply = second.json();

    assert_eq!(second.receipt.settings_snapshot.harness, Harness::Fake);
    wait_status(&client, by_default, first, CommandStatus::Completed).await;
    wait_status(
        &client,
        chosen,
        second.receipt.command_id,
        CommandStatus::Completed,
    )
    .await;

    let texts = |adapter: &FakeAdapter| -> Vec<String> {
        adapter
            .starts()
            .into_iter()
            .map(|start| start.text)
            .collect()
    };

    assert_eq!(texts(&claude), vec!["to claude"]);
    assert_eq!(texts(&fake), vec!["to fake"]);

    let list: ConversationList = client.get("/v1/conversations").await.json();
    let harness_of = |id| {
        list.conversations
            .iter()
            .find(|summary| summary.conversation_id == id)
            .unwrap()
            .harness
    };

    assert_eq!(harness_of(by_default), Harness::Claude);
    assert_eq!(harness_of(chosen), Harness::Fake);
}

#[tokio::test]
async fn a_disabled_harness_is_unsupported_and_stores_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = ConversationId::new_v7();
    let refused = create(&client, id, Some("codex")).await;

    assert_eq!(refused.status, 422, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::Unsupported);

    let list: ConversationList = client.get("/v1/conversations").await.json();

    assert!(list.conversations.is_empty(), "nothing stored");

    let retried = create(&client, id, Some("fake")).await;

    assert_eq!(retried.status, 201, "{}", retried.body);
    assert!(!retried.json::<ConversationCreatedReply>().replayed);
}

#[tokio::test]
async fn the_harness_is_part_of_create_idempotency() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start_harnesses(
        dir.path(),
        vec![
            (Harness::Fake, FakeAdapter::new(Barriers::new())),
            (Harness::Claude, FakeAdapter::new(Barriers::new())),
        ],
    );
    let client = server.client();
    let id = ConversationId::new_v7();

    assert_eq!(create(&client, id, None).await.status, 201);
    assert_eq!(create(&client, id, Some("fake")).await.status, 200);
    assert_eq!(create(&client, id, None).await.status, 200);

    let conflict = create(&client, id, Some("claude")).await;

    assert_eq!(conflict.status, 409, "{}", conflict.body);
    assert_eq!(
        conflict.json::<ErrorReply>().error,
        ErrorCode::ConversationIdConflict
    );
}

#[tokio::test]
async fn resume_passes_the_session_id_the_agent_reported() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let reported = NativeSessionId("codex-thread-7".to_owned());

    adapter.push_script(
        Script::new()
            .step(Step::Emit(AdapterEvent::SessionStarted {
                native_session_id: reported.clone(),
                model: "gpt".to_owned(),
            }))
            .text("chose my own id")
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = support::flow::create_conversation(&client).await;
    let first = send_new(&client, conversation, "first").await;

    wait_status(&client, conversation, first, CommandStatus::Completed).await;

    let second = send_new(&client, conversation, "second").await;

    wait_status(&client, conversation, second, CommandStatus::Completed).await;

    let starts = adapter.starts();

    assert!(!starts[0].resume);
    assert_ne!(starts[0].native_session_id, reported, "server id first");
    assert!(uuid::Uuid::parse_str(&starts[0].native_session_id.0).is_ok());
    assert!(starts[1].resume);
    assert_eq!(starts[1].native_session_id, reported);
}

#[tokio::test]
async fn a_conversation_whose_harness_is_gone_refuses_new_sends() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conversation = support::flow::create_conversation(&server.client()).await;

    server.stop();

    let claude_only = vec![(Harness::Claude, FakeAdapter::new(Barriers::new()))];
    let server = TestServer::start_harnesses(dir.path(), claude_only);
    let reply = send(&server.client(), conversation, CommandId::new_v7(), "hi").await;

    assert_eq!(reply.status, 422, "{}", reply.body);
    assert_eq!(reply.json::<ErrorReply>().error, ErrorCode::Unsupported);
}
