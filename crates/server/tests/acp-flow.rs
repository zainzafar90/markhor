#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::{BlockKind, ConversationList};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::reply::EnvironmentInfo;
use serde_json::json;

use support::acp::{AcpWorld, assistant_text};
use support::flow::{page, send_new, wait_status};

fn chunk(text: &str) -> serde_json::Value {
    json!({ "update": { "sessionUpdate": "agent_message_chunk",
                        "content": { "type": "text", "text": text } } })
}

fn scenario() -> serde_json::Value {
    json!({ "load_session": true, "prompt": [
        chunk("Hello "),
        { "update": { "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
                      "status": "in_progress", "rawInput": { "command": "ls" } } },
        { "update": { "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                      "status": "completed",
                      "content": [{ "type": "content", "content": { "type": "text", "text": "a.txt" } }] } },
        chunk("world"),
    ] })
}

#[tokio::test]
async fn the_environment_lists_the_configured_acp_agent_and_never_its_command() {
    let world = AcpWorld::start(scenario()).await;
    let reply = world.client().get("/v1/environment").await;
    let info: EnvironmentInfo = reply.json();

    assert!(info.harnesses.contains(&Harness::Acp));
    assert_eq!(info.acp_agents.len(), 1);
    assert_eq!(info.acp_agents[0].id.as_str(), "hermes");
    assert_eq!(info.acp_agents[0].label, "Fake");
    assert!(!reply.body.contains("fake-acp-agent"), "{}", reply.body);
}

#[tokio::test]
async fn an_acp_chat_runs_through_the_server_streams_its_blocks_and_keeps_its_agent_warm() {
    let world = AcpWorld::start(scenario()).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let first = send_new(&client, chat, "Say hello").await;

    wait_status(&client, chat, first, CommandStatus::Completed).await;

    assert_eq!(assistant_text(&client, chat).await, ["Hello ", "world"]);

    let tool = page(&client, chat)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::Tool {
                name,
                output_preview,
                ..
            } => Some((name, output_preview)),
            _ => None,
        });

    assert_eq!(tool, Some(("Bash".to_owned(), Some("a.txt".to_owned()))));

    let second = send_new(&client, chat, "And again").await;

    wait_status(&client, chat, second, CommandStatus::Completed).await;

    let methods = world.methods();
    let count = |name: &str| methods.iter().filter(|method| *method == name).count();

    assert_eq!(count("session/load"), 0, "the warm agent keeps its session");
    assert_eq!(count("initialize"), 1, "the second turn reuses the agent");
    assert_eq!(count("session/prompt"), 2);

    assert_eq!(
        world
            .methods()
            .iter()
            .filter(|method| *method == "session/new")
            .count(),
        1
    );
}

#[tokio::test]
async fn the_chat_list_says_which_acp_agent_a_chat_runs() {
    let world = AcpWorld::start(scenario()).await;
    let chat = world.chat(json!({})).await;
    let list: ConversationList = world.client().get("/v1/conversations").await.json();

    let summary = list
        .conversations
        .iter()
        .find(|c| c.conversation_id == chat)
        .unwrap();

    assert_eq!(summary.harness, Harness::Acp);

    assert_eq!(
        summary.acp_agent.as_ref().map(|id| id.as_str()),
        Some("hermes")
    );
}

#[tokio::test]
async fn an_acp_chat_must_name_a_configured_agent_and_no_other_chat_may() {
    let world = AcpWorld::start(scenario()).await;
    let client = world.client();

    let create = |extra: serde_json::Value| {
        let mut body =
            json!({ "conversation_id": markhor_contract::ids::ConversationId::new_v7() });

        for (key, value) in extra.as_object().unwrap() {
            body[key] = value.clone();
        }

        let client = client.clone();

        async move { client.post("/v1/conversations", &body).await }
    };

    assert_eq!(create(json!({ "harness": "acp" })).await.status, 400);

    assert_eq!(
        create(json!({ "harness": "acp", "acp_agent": "gemini" }))
            .await
            .status,
        400
    );

    assert_eq!(
        create(json!({ "harness": "fake", "acp_agent": "hermes" }))
            .await
            .status,
        400
    );

    assert_eq!(
        create(json!({ "harness": "acp", "acp_agent": "../fake" }))
            .await
            .status,
        400
    );

    assert_eq!(
        create(json!({ "harness": "acp", "acp_agent": "hermes" }))
            .await
            .status,
        201
    );
}

#[tokio::test]
async fn the_agents_command_list_is_served_for_its_chat() {
    let mut scenario = scenario();

    scenario["commands"] = json!([{ "name": "web", "description": "Search the web" }]);

    let world = AcpWorld::start(scenario).await;
    let chat = world.chat(json!({})).await;

    let reply = world
        .client()
        .get(&format!("/v1/conversations/{chat}/agent-commands"))
        .await;

    let body: serde_json::Value = reply.value();

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(body["harness"], "acp");
    assert_eq!(body["commands"][0]["name"], "web");
    assert!(!world.methods().contains(&"session/prompt".to_owned()));
}
