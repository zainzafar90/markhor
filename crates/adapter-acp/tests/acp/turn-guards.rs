use std::time::Duration;

use markhor_contract::adapter::{Adapter, TurnEndStatus};
use serde_json::json;

use crate::fake_acp::{FakeAcp, collect, ended, run_to_end, start, text_of};

fn chunk(text: &str) -> serde_json::Value {
    json!({ "update": { "sessionUpdate": "agent_message_chunk",
                        "content": { "type": "text", "text": text } } })
}

#[tokio::test]
async fn an_update_for_another_session_never_enters_this_chat() {
    let fake = FakeAcp::new(json!({ "prompt": [
        chunk("mine "),
        { "foreign": { "sessionUpdate": "agent_message_chunk",
                       "content": { "type": "text", "text": "stolen " } } },
        chunk("done"),
    ] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(text_of(&events), "mine done");
    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
}

#[tokio::test]
async fn an_agent_that_closes_stdin_but_keeps_stdout_open_fails_the_turn_promptly() {
    let fake = FakeAcp::new(json!({ "close_stdin": true, "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Failed);
}

#[tokio::test]
async fn a_stop_during_model_setup_never_sends_the_prompt() {
    let fake = FakeAcp::new(json!({
        "models": { "current": "m1", "available": ["m1", "m2"] },
        "set_model_sleep": 1,
        "prompt": [],
    }));
    let mut request = fake.request("hi");

    request.model = Some("m2".to_owned());

    let (_adapter, mut handle) = start(&fake, request);

    tokio::time::sleep(Duration::from_millis(400)).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Interrupted);
    assert!(!fake.methods().contains(&"session/prompt".to_owned()));
}

#[tokio::test]
async fn the_command_probe_refuses_an_agent_request_that_arrives_after_session_new() {
    let fake = FakeAcp::new(json!({
        "ask_after_new": "fs/read_text_file",
        "commands": [{ "name": "web" }],
    }));
    let commands = fake
        .adapter()
        .probe_commands(&fake.cwd)
        .await
        .unwrap()
        .unwrap();
    let answer = fake
        .received()
        .into_iter()
        .find(|message| message["id"] == 902 && message.get("method").is_none())
        .unwrap();

    assert_eq!(commands.len(), 1);
    assert_eq!(answer["error"]["code"], -32601);
}
