#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, ProbePlan};
use markhor_contract::adapter::ProbeError;
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind, AgentCommandsReply};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::client::Client;
use support::server::TestServer;

async fn chat(client: &Client) -> ConversationId {
    let id = ConversationId::new_v7();

    client
        .post("/v1/conversations", &json!({ "conversation_id": id }))
        .await;

    id
}

async fn commands(client: &Client, chat: ConversationId) -> AgentCommandsReply {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/agent-commands"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

#[tokio::test]
async fn the_chat_agent_list_is_served_and_reused_until_it_goes_stale() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let review = AgentCommand {
        name: "review".to_owned(),
        description: Some("Review the diff".to_owned()),
        kind: AgentCommandKind::Command,
    };

    adapter
        .probes
        .push_commands(ProbePlan::Answer(Ok(vec![review.clone()])));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = chat(&client).await;
    let first = commands(&client, id).await;
    let again = commands(&client, id).await;

    assert_eq!(first.harness, Harness::Fake);
    assert_eq!(first.commands, Some(vec![review.clone()]));
    assert_eq!(again.commands, Some(vec![review]));
    assert_eq!(adapter.probes.commands_asked(), 1);
}

#[tokio::test]
async fn a_failed_read_is_unknown_with_a_reason_never_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let down = ProbeError::Failed("agent would not start".to_owned());

    adapter.probes.push_commands(ProbePlan::Answer(Err(down)));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let id = chat(&client).await;
    let failed = commands(&client, id).await;
    let missing = client
        .get(&format!(
            "/v1/conversations/{}/agent-commands",
            ConversationId::new_v7()
        ))
        .await;

    assert_eq!(failed.commands, None);
    assert_eq!(failed.problem.as_deref(), Some("agent would not start"));
    assert_eq!(missing.status, 404);
}
