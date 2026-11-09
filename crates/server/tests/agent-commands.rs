#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, ProbePlan, Script, Step};
use markhor_contract::adapter::{AdapterEvent, ProbeError, TurnEndStatus};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind, AgentCommandsReply};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::client::Client;
use support::flow::{journal, send_new, wait_status};
use support::server::TestServer;

async fn chat(client: &Client) -> ConversationId {
    let id = ConversationId::new_v7();

    client
        .post("/v1/conversations", &json!({ "conversation_id": id }))
        .await;

    id
}

async fn chat_in(client: &Client, cwd: &std::path::Path) -> ConversationId {
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "cwd": cwd });

    client.post("/v1/conversations", &body).await;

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

#[tokio::test]
async fn a_mid_turn_list_from_the_agent_replaces_the_cached_one_without_a_probe() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let named = |name: &str| AgentCommand {
        name: name.to_owned(),
        description: None,
        kind: AgentCommandKind::Command,
    };

    adapter
        .probes
        .push_commands(ProbePlan::Answer(Ok(vec![named("old")])));
    adapter.push_script(
        Script::new()
            .step(Step::Emit(AdapterEvent::Commands(vec![named("fresh")])))
            .end(TurnEndStatus::Completed, None),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = chat(&client).await;

    commands(&client, id).await;

    let turn = send_new(&client, id, "go").await;

    wait_status(&client, id, turn, CommandStatus::Completed).await;

    let after = commands(&client, id).await;

    assert_eq!(after.commands, Some(vec![named("fresh")]));
    assert_eq!(adapter.probes.commands_asked(), 1);
}

#[tokio::test]
async fn a_changed_mid_turn_list_journals_one_event_and_an_unchanged_one_none() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let named = |name: &str| AgentCommand {
        name: name.to_owned(),
        description: None,
        kind: AgentCommandKind::Command,
    };

    adapter
        .probes
        .push_commands(ProbePlan::Answer(Ok(vec![named("old")])));
    adapter.push_script(
        Script::new()
            .step(Step::Emit(AdapterEvent::Commands(vec![named("fresh")])))
            .step(Step::Emit(AdapterEvent::Commands(vec![named("fresh")])))
            .end(TurnEndStatus::Completed, None),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = chat(&client).await;

    commands(&client, id).await;

    let turn = send_new(&client, id, "go").await;

    wait_status(&client, id, turn, CommandStatus::Completed).await;

    let changed: Vec<_> = journal(&client)
        .await
        .into_iter()
        .filter(|envelope| matches!(envelope.event, Event::RunCommandsChanged {}))
        .collect();

    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].conversation_id, Some(id));
}

#[tokio::test]
async fn each_chat_sharing_a_folder_gets_its_own_changed_list_event() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let fresh = AgentCommand {
        name: "fresh".to_owned(),
        description: None,
        kind: AgentCommandKind::Command,
    };

    adapter.probes.push_commands(ProbePlan::Answer(Ok(vec![])));

    for _ in 0..2 {
        adapter.push_script(
            Script::new()
                .step(Step::Emit(AdapterEvent::Commands(vec![fresh.clone()])))
                .end(TurnEndStatus::Completed, None),
        );
    }

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let first = chat_in(&client, dir.path()).await;
    let second = chat_in(&client, dir.path()).await;

    commands(&client, first).await;

    for id in [first, second] {
        let turn = send_new(&client, id, "go").await;

        wait_status(&client, id, turn, CommandStatus::Completed).await;
    }

    let told: Vec<_> = journal(&client)
        .await
        .into_iter()
        .filter(|envelope| matches!(envelope.event, Event::RunCommandsChanged {}))
        .filter_map(|envelope| envelope.conversation_id)
        .collect();

    assert_eq!(told, vec![first, second]);
}
