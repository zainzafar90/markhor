#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::usage_summary::{ChatUsageReply, UsageSummaryReply};
use serde_json::json;

use support::client::Client;
use support::flow::{send_new, wait_status};
use support::server::TestServer;
use support::usage_flow::partial_turn;

async fn chat(client: &Client) -> ConversationId {
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "harness": "claude" });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);
    id
}

async fn run(client: &Client, id: ConversationId, text: &str) {
    let command = send_new(client, id, text).await;

    wait_status(client, id, command, CommandStatus::Completed).await;
}

async fn chat_usage(client: &Client, id: ConversationId) -> ChatUsageReply {
    let reply = client.get(&format!("/v1/conversations/{id}/usage")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    reply.json()
}

#[tokio::test]
async fn chat_usage_sums_only_that_chat_and_flags_missing_sub_agents() {
    let dir = tempfile::tempdir().unwrap();
    let claude = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Claude, claude.clone())]);
    let client = server.client();
    let (busy, other, idle) = (
        chat(&client).await,
        chat(&client).await,
        chat(&client).await,
    );

    claude.push_script(partial_turn(100, 10));
    claude.push_script(Script::new().session().usage(40, 4).completed());
    claude.push_script(Script::new().session().text("no usage").completed());
    claude.push_script(Script::new().session().usage(7, 1).completed());
    run(&client, busy, "one").await;
    run(&client, busy, "two").await;
    run(&client, busy, "three").await;
    run(&client, other, "elsewhere").await;

    let usage = chat_usage(&client, busy).await;
    let counts = usage.counts.unwrap();

    assert_eq!(usage.conversation_id, busy);
    assert_eq!(
        (usage.runs, usage.unknown_runs, usage.partial_runs),
        (3, 1, 1)
    );
    assert_eq!(
        (counts.uncached_input_tokens, counts.output_tokens),
        (140, 14)
    );
    assert_eq!(chat_usage(&client, other).await.runs, 1);

    let nothing = chat_usage(&client, idle).await;

    assert_eq!((nothing.runs, nothing.counts), (0, None));

    let missing = ConversationId::new_v7();

    assert_eq!(
        client
            .get(&format!("/v1/conversations/{missing}/usage"))
            .await
            .status,
        404
    );
    assert_eq!(client.get("/v1/conversations/nope/usage").await.status, 400);
}

#[tokio::test]
async fn summary_counts_children_unknown_runs_as_partial_not_exact() {
    let dir = tempfile::tempdir().unwrap();
    let claude = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Claude, claude.clone())]);
    let client = server.client();
    let id = chat(&client).await;

    claude.push_script(partial_turn(100, 10));
    claude.push_script(Script::new().session().usage(40, 4).completed());
    run(&client, id, "one").await;
    run(&client, id, "two").await;

    let week: UsageSummaryReply = client.get("/v1/usage/summary?range=week").await.json();
    let agent = &week.agents[0];

    assert_eq!(
        (agent.runs, agent.unknown_runs, agent.partial_runs),
        (2, 0, 1)
    );
    assert_eq!(agent.models[0].partial_runs, 1);
    assert_eq!(agent.counts.unwrap().uncached_input_tokens, 140);
}
