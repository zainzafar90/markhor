#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use markhor_contract::usage_summary::ChatUsageReply;
use serde_json::json;

use support::flow::{send_new, wait_status};
use support::server::TestServer;

fn state(name: &str, state: McpConnection) -> McpServerState {
    McpServerState {
        name: name.to_owned(),
        state,
    }
}

#[tokio::test]
async fn chat_usage_lists_the_newest_state_of_each_reported_server() {
    let dir = tempfile::tempdir().unwrap();
    let claude = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Claude, claude.clone())]);
    let client = server.client();
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "harness": "claude" });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    claude.push_script(
        Script::new()
            .session()
            .mcp_server("linear", McpConnection::NeedsAuth)
            .mcp_server("github", McpConnection::Connected)
            .completed(),
    );
    claude.push_script(
        Script::new()
            .session()
            .mcp_server("linear", McpConnection::Connected)
            .completed(),
    );

    for text in ["one", "two"] {
        let command = send_new(&client, id, text).await;

        wait_status(&client, id, command, CommandStatus::Completed).await;
    }

    let reply = client.get(&format!("/v1/conversations/{id}/usage")).await;
    let usage: ChatUsageReply = reply.json();

    assert_eq!(
        usage.mcp_servers,
        vec![
            state("github", McpConnection::Connected),
            state("linear", McpConnection::Connected),
        ]
    );
}

#[tokio::test]
async fn a_chat_with_no_reports_lists_no_servers() {
    let dir = tempfile::tempdir().unwrap();
    let claude = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Claude, claude)]);
    let client = server.client();
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "harness": "claude" });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    let usage: ChatUsageReply = client
        .get(&format!("/v1/conversations/{id}/usage"))
        .await
        .json();

    assert!(usage.mcp_servers.is_empty());
}

#[tokio::test]
async fn a_later_snapshot_clears_servers_it_leaves_out() {
    let dir = tempfile::tempdir().unwrap();
    let claude = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Claude, claude.clone())]);
    let client = server.client();
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "harness": "claude" });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    let snapshots = [
        vec![
            state("linear", McpConnection::Connected),
            state("github", McpConnection::Connected),
        ],
        vec![state("github", McpConnection::Connected)],
        Vec::new(),
    ];
    let expected = [2, 1, 0];

    for (index, (snapshot, count)) in snapshots.into_iter().zip(expected).enumerate() {
        claude.push_script(Script::new().session().mcp_snapshot(snapshot).completed());

        let command = send_new(&client, id, &format!("turn {index}")).await;

        wait_status(&client, id, command, CommandStatus::Completed).await;

        let usage: ChatUsageReply = client
            .get(&format!("/v1/conversations/{id}/usage"))
            .await
            .json();

        assert_eq!(usage.mcp_servers.len(), count, "after snapshot {index}");
    }
}
