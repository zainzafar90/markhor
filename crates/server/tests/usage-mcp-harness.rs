#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{ProbePlan, Script};
use markhor_contract::adapter::ProbeError;
use markhor_contract::mcp_server_state::{McpConnection, McpLoginReply, McpServerState};
use markhor_contract::usage_summary::ChatUsageReply;

use support::client::Client;
use support::flow::create_conversation;
use support::handoff::{pick, say, start};

fn state(name: &str, state: McpConnection) -> McpServerState {
    McpServerState {
        name: name.to_owned(),
        state,
    }
}

async fn servers(
    client: &Client,
    chat: markhor_contract::ids::ConversationId,
) -> Vec<McpServerState> {
    let usage: ChatUsageReply = client
        .get(&format!("/v1/conversations/{chat}/usage"))
        .await
        .json();

    usage.mcp_servers
}

#[tokio::test]
async fn a_claude_snapshot_leaves_servers_codex_reported_in_the_same_chat() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let claude_snapshot = |servers| Script::new().session().mcp_snapshot(servers).completed();

    agents.claude.push_script(claude_snapshot(vec![
        state("github", McpConnection::Connected),
        state("linear", McpConnection::Connected),
    ]));
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    agents.codex.push_script(
        Script::new()
            .session()
            .mcp_server("docs", McpConnection::NeedsAuth)
            .completed(),
    );
    say(&client, chat, "two").await;
    pick(&client, chat, "claude").await;
    agents.claude.push_script(claude_snapshot(vec![state(
        "github",
        McpConnection::Failed,
    )]));
    say(&client, chat, "three").await;

    assert_eq!(
        servers(&client, chat).await,
        vec![
            state("docs", McpConnection::NeedsAuth),
            state("github", McpConnection::Failed),
        ]
    );
    server.stop();
}

#[tokio::test]
async fn codex_dropping_github_keeps_the_github_claude_reported() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let github = || vec![state("github", McpConnection::Connected)];

    agents
        .claude
        .push_script(Script::new().session().mcp_snapshot(github()).completed());
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    agents
        .codex
        .push_script(Script::new().session().mcp_snapshot(github()).completed());
    say(&client, chat, "two").await;
    agents
        .codex
        .push_script(Script::new().session().mcp_snapshot(Vec::new()).completed());
    say(&client, chat, "three").await;

    assert_eq!(servers(&client, chat).await, github());
    server.stop();
}

async fn needs_sign_in_chat(
    client: &Client,
    agents: &support::handoff::Agents,
) -> markhor_contract::ids::ConversationId {
    let chat = create_conversation(client).await;

    agents.claude.push_script(
        Script::new()
            .session()
            .mcp_server("linear", McpConnection::NeedsAuth)
            .mcp_server("github", McpConnection::Connected)
            .completed(),
    );
    say(client, chat, "one").await;

    chat
}

fn authenticate(chat: markhor_contract::ids::ConversationId, name: &str) -> String {
    format!("/v1/conversations/{chat}/mcp/{name}/authenticate")
}

#[tokio::test]
async fn authenticate_returns_the_agents_sign_in_url_for_a_server_that_needs_it() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = needs_sign_in_chat(&client, &agents).await;

    agents.claude.probes.push_login(ProbePlan::Answer(Ok(
        "https://auth.example/authorize?s=1".to_owned()
    )));

    let reply = client
        .post(&authenticate(chat, "linear"), &serde_json::json!({}))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let login: McpLoginReply = reply.json();

    assert_eq!(
        login.authorization_url,
        "https://auth.example/authorize?s=1"
    );
    server.stop();
}

#[tokio::test]
async fn authenticate_refuses_unknown_connected_unsupported_and_unsafe_answers() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = needs_sign_in_chat(&client, &agents).await;
    let post = |name: &'static str| {
        let client = &client;

        async move {
            client
                .post(&authenticate(chat, name), &serde_json::json!({}))
                .await
        }
    };

    assert_eq!(post("nobody").await.status, 404);
    assert_eq!(post("github").await.status, 400);
    assert_eq!(post("linear").await.status, 422, "claude has no sign-in");

    agents
        .claude
        .probes
        .push_login(ProbePlan::Answer(Ok("javascript:alert(1)".to_owned())));
    assert_eq!(post("linear").await.status, 400, "only web URLs open");

    agents
        .claude
        .probes
        .push_login(ProbePlan::Answer(Err(ProbeError::Failed(
            "boom".to_owned(),
        ))));
    assert_eq!(post("linear").await.status, 400);
    server.stop();
}
