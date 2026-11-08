#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, ProbePlan};
use markhor_contract::adapter::ProbeError;
use markhor_contract::block::ConversationList;
use markhor_contract::chat_settings::{ChatSettingsReply, Subagents};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::model_list::{ModelInfo, ModelSource, ModelsReply, ProbedModels};
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;
use support::usage_flow::set_model;

fn listed(source: ModelSource) -> ProbedModels {
    ProbedModels {
        source,
        models: vec![ModelInfo {
            id: "opus".to_owned(),
            label: "Opus".to_owned(),
            is_default: false,
            efforts: Some(vec!["high".to_owned()]),
            context_window: None,
            accepts_images: None,
        }],
    }
}

#[tokio::test]
async fn every_agent_lists_or_says_why_not() {
    let dir = tempfile::tempdir().unwrap();
    let fakes = [Harness::Claude, Harness::Codex, Harness::Opencode]
        .map(|harness| (harness, FakeAdapter::new(Barriers::new())));
    let unavailable = ProbeError::Unavailable("no OpenCode server is running".to_owned());

    fakes[0]
        .1
        .probes
        .push_models(ProbePlan::Answer(Ok(listed(ModelSource::Static))));
    fakes[1]
        .1
        .probes
        .push_models(ProbePlan::Answer(Ok(listed(ModelSource::Agent))));
    fakes[2]
        .1
        .probes
        .push_models(ProbePlan::Answer(Err(unavailable)));

    let server = TestServer::start_harnesses(dir.path(), fakes.to_vec());
    let client = server.client();
    let all: ModelsReply = client.get("/v1/models").await.json();
    let rows: Vec<_> = all
        .agents
        .iter()
        .map(|agent| (agent.harness, agent.source, agent.fetched_at.is_some()))
        .collect();

    assert_eq!(
        rows,
        [
            (Harness::Claude, Some(ModelSource::Static), false),
            (Harness::Codex, Some(ModelSource::Agent), true),
            (Harness::Opencode, None, false),
        ]
    );
    assert_eq!(all.agents[2].models, None);
    assert_eq!(all.agents[1].models.as_ref().unwrap()[0].id, "opus");

    let codex: ModelsReply = client.get("/v1/models?harness=codex").await.json();

    assert_eq!(codex.agents, all.agents[1..2]);
    assert_eq!(fakes[1].1.probes.models_asked(), 1, "served from memory");
    assert_eq!(client.get("/v1/models?harness=nope").await.status, 400);

    let pi_off: ErrorReply = client.get("/v1/models?harness=pi").await.json();

    assert_eq!(
        pi_off.error,
        ErrorCode::Unsupported,
        "pi is known, just off"
    );

    let fake_off: ErrorReply = client.get("/v1/models?harness=fake").await.json();

    assert_eq!(fake_off.error, ErrorCode::Unsupported);
}

#[tokio::test]
async fn a_chat_default_model_sticks_across_turns_and_warns_once() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = create_conversation(&client).await;
    let before_any_turn: ChatSettingsReply =
        serde_json::from_value(set_model(&client, id, "fake-large").await).unwrap();

    assert!(!before_any_turn.uncached_reread);

    for text in ["one", "two"] {
        let command = send_new(&client, id, text).await;

        wait_status(&client, id, command, CommandStatus::Completed).await;
    }

    let switched: ChatSettingsReply =
        serde_json::from_value(set_model(&client, id, "fake-small[1m]").await).unwrap();
    let again: ChatSettingsReply =
        serde_json::from_value(set_model(&client, id, "fake-small[1m]").await).unwrap();
    let command = send_new(&client, id, "three").await;

    wait_status(&client, id, command, CommandStatus::Completed).await;

    let models: Vec<_> = adapter
        .starts()
        .into_iter()
        .map(|start| start.model)
        .collect();
    let path = format!("/v1/conversations/{id}/settings");
    let list: ConversationList = client.get("/v1/conversations").await.json();

    assert!(switched.uncached_reread && !switched.replayed);
    assert!(again.replayed && !again.uncached_reread);
    assert_eq!(again.subagents, Subagents::On);
    assert_eq!(list.conversations[0].default_model, "fake-small[1m]");
    assert_eq!(
        models,
        [
            Some("fake-large".into()),
            Some("fake-large".into()),
            Some("fake-small[1m]".into())
        ]
    );

    for bad in [
        json!({}),
        json!({ "default_model": "--help" }),
        json!({ "default_model": "a b" }),
    ] {
        assert_eq!(client.post(&path, &bad).await.status, 400, "{bad}");
    }
}
