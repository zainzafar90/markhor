#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::{Value, json};

use support::acp::{AcpWorld, running_run_id};
use support::approval::{approval_status, decide, wait_approval};
use support::flow::{journal, of_type, send_new, wait_status};

fn permission(options: &[(&str, &str)]) -> Value {
    let options: Vec<Value> = options
        .iter()
        .map(|(id, kind)| json!({ "optionId": id, "name": id, "kind": kind }))
        .collect();

    json!({ "permission": {
        "toolCall": { "toolCallId": "t1", "kind": "execute", "title": "Run it",
                      "rawInput": { "command": "touch markhor-acp-test" } },
        "options": options,
    } })
}

fn agent_outcome(world: &AcpWorld) -> Value {
    world
        .received()
        .into_iter()
        .find(|message| message["id"] == 901 && message.get("method").is_none())
        .unwrap()["result"]["outcome"]
        .clone()
}

async fn interrupt(world: &AcpWorld, command: CommandId) {
    let client = world.client();
    let run = running_run_id(&client, command).await;
    let body = json!({
        "command_id": CommandId::new_v7(), "kind": "interrupt", "text": "",
        "settings": { "model": null }, "expected_run_id": run,
    });
    let chat = of_type(&journal(&client).await, "run.started")[0]
        .conversation_id
        .unwrap();
    let reply = client
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await;

    assert_eq!(reply.status, 201, "{}", reply.body);
}

#[tokio::test]
async fn a_permission_request_shows_as_an_approval_any_device_can_answer_and_allow_picks_allow_once()
 {
    let scenario =
        json!({ "prompt": [permission(&[("once", "allow_once"), ("no", "reject_once")])] });
    let world = AcpWorld::start(scenario).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let command = send_new(&client, chat, "go").await;
    let approval = wait_approval(&client, chat).await;

    assert_eq!(decide(&client, approval, "allow").await.status, 200);
    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(
        agent_outcome(&world),
        json!({ "outcome": "selected", "optionId": "once" })
    );
}

#[tokio::test]
async fn denying_a_request_with_only_reject_options_selects_a_reject() {
    let scenario =
        json!({ "prompt": [permission(&[("no", "reject_once"), ("never", "reject_always")])] });
    let world = AcpWorld::start(scenario).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let command = send_new(&client, chat, "go").await;
    let approval = wait_approval(&client, chat).await;

    assert_eq!(decide(&client, approval, "deny").await.status, 200);
    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(
        agent_outcome(&world),
        json!({ "outcome": "selected", "optionId": "no" })
    );
}

#[tokio::test]
async fn run_started_names_the_acp_agent_that_ran_the_turn() {
    let world = AcpWorld::start(json!({ "prompt": [] })).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let command = send_new(&client, chat, "go").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let events = journal(&client).await;
    let started = of_type(&events, "run.started");

    match &started[0].event {
        markhor_contract::event::Event::RunStarted {
            harness, acp_agent, ..
        } => {
            assert_eq!(harness.map(|h| h.as_str()), Some("acp"));
            assert_eq!(acp_agent.as_ref().map(|a| a.as_str()), Some("hermes"));
        }
        other => panic!("not run.started: {other:?}"),
    }
}

#[tokio::test]
async fn full_access_still_asks_when_the_agent_offers_no_allow_option() {
    let scenario = json!({ "prompt": [permission(&[("no", "reject_once")])] });
    let world = AcpWorld::start(scenario).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let settings = json!({ "permission_mode": "full_access" });
    let reply = client
        .post(&format!("/v1/conversations/{chat}/settings"), &settings)
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let command = send_new(&client, chat, "go").await;
    let approval = wait_approval(&client, chat).await;

    assert_eq!(
        approval_status(&client, chat).await,
        markhor_contract::event::ApprovalStatus::Pending
    );
    assert_eq!(decide(&client, approval, "deny").await.status, 200);
    wait_status(&client, chat, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn stop_sends_session_cancel_and_the_turn_ends_interrupted() {
    let world = AcpWorld::start(json!({ "prompt": [{ "wait_cancel": true }] })).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let command = send_new(&client, chat, "long job").await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    interrupt(&world, command).await;
    wait_status(&client, chat, command, CommandStatus::Interrupted).await;
    assert!(world.methods().contains(&"session/cancel".to_owned()));
}

#[tokio::test]
async fn an_agent_that_dies_mid_turn_leaves_the_run_unknown_with_send_again() {
    let scenario = json!({ "prompt": [{ "die": 9 }] });
    let world = AcpWorld::start(scenario).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let command = send_new(&client, chat, "go").await;

    wait_status(&client, chat, command, CommandStatus::DispatchUnknown).await;
}

#[tokio::test]
async fn an_agent_that_needs_a_sign_in_ends_failed_with_the_sign_in_text() {
    let scenario = json!({ "auth_required_at": "session/new",
        "auth_methods": [{ "id": "k", "name": "API key" }] });
    let world = AcpWorld::start(scenario).await;
    let client = world.client();
    let chat = world.chat(json!({})).await;
    let command = send_new(&client, chat, "go").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;

    let ended = of_type(&journal(&client).await, "run.ended")[0].clone();
    let text = serde_json::to_string(&ended).unwrap();

    assert!(text.contains("Sign in to Fake"), "{text}");
    assert!(text.contains("signed_out"), "{text}");
}
