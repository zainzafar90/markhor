use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::context_window::ContextFill;
use serde_json::json;

use crate::fake_acp::{FakeAcp, ended, run_to_end, start, text_of};

fn chunk(kind: &str, text: &str) -> serde_json::Value {
    json!({ "update": { "sessionUpdate": kind, "content": { "type": "text", "text": text } } })
}

#[tokio::test]
async fn a_scripted_turn_streams_thinking_text_a_tool_a_plan_and_completes() {
    let fake = FakeAcp::new(json!({ "prompt": [
        chunk("agent_thought_chunk", "hmm"),
        chunk("agent_message_chunk", "Hello "),
        { "update": { "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
                      "status": "in_progress", "rawInput": { "command": "ls" } } },
        { "update": { "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "completed",
                      "content": [{ "type": "content", "content": { "type": "text", "text": "a b" } }] } },
        { "update": { "sessionUpdate": "plan", "entries": [
            { "content": "write", "status": "in_progress", "priority": "high" }] } },
        chunk("agent_message_chunk", "world"),
        { "update": { "sessionUpdate": "usage_update", "used": 900, "size": 200000 } },
    ] }));

    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert!(matches!(
        &events[0],
        AdapterEvent::SessionStarted { native_session_id, model }
            if native_session_id.0 == "agent-session-1" && model == "default"
    ));

    assert_eq!(events[1], AdapterEvent::ReasoningDelta("hmm".to_owned()));
    assert_eq!(text_of(&events), "Hello world");

    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::ToolCall { name, input, .. } if name == "Bash" && input == r#"{"command":"ls"}"#
    )));

    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::ToolResult { output, is_error: false, .. } if output == "a b"
    )));

    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::ToolCall { name, .. } if name == "TodoWrite"
    )));

    assert!(events.contains(&AdapterEvent::Context(ContextFill {
        used_tokens: 900,
        window_tokens: Some(200_000)
    })));

    assert_eq!(ended(&events), (TurnEndStatus::Completed, None));

    assert_eq!(
        fake.methods(),
        ["initialize", "session/new", "session/prompt"]
    );
}

#[tokio::test]
async fn a_finished_agent_sees_stdin_close_and_saves_before_it_is_stopped() {
    let fake = FakeAcp::new(json!({ "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    run_to_end(&mut handle).await;

    /* the channel closes once the stop has run */
    assert!(handle.events.recv().await.is_none());
    assert!(fake.saved(), "the agent was killed before it could save");
}

#[tokio::test]
async fn completed_arrives_before_a_lingering_agent_is_stopped() {
    let fake = FakeAcp::new(json!({ "prompt": [], "linger_on_eof": 5 }));
    let started = std::time::Instant::now();
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert!(
        started.elapsed() < Duration::from_millis(1500),
        "Completed waited for the stop grace: {:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn a_stop_reason_other_than_end_turn_never_completes_and_names_the_reason() {
    for reason in ["refusal", "max_tokens", "max_turn_requests"] {
        let fake = FakeAcp::new(json!({ "prompt": [{ "stop": reason }] }));
        let (_adapter, mut handle) = start(&fake, fake.request("hi"));
        let (status, error) = ended(&run_to_end(&mut handle).await);

        assert_eq!(status, TurnEndStatus::Failed, "{reason}");
        assert!(error.unwrap().contains(reason), "{reason}");
    }
}

#[tokio::test]
async fn the_agents_own_cancelled_stop_reason_ends_interrupted() {
    let fake = FakeAcp::new(json!({ "prompt": [{ "stop": "cancelled" }] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    assert_eq!(
        ended(&run_to_end(&mut handle).await).0,
        TurnEndStatus::Interrupted
    );
}

#[tokio::test]
async fn an_error_answer_to_the_prompt_fails_the_turn_with_the_agents_words() {
    let fake = FakeAcp::new(
        json!({ "prompt": [{ "error": { "code": -32603, "message": "model overloaded" } }] }),
    );

    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let (status, error) = ended(&run_to_end(&mut handle).await);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("model overloaded"));
}

#[tokio::test]
async fn an_update_kind_markhor_does_not_know_is_ignored_and_the_turn_still_completes() {
    let fake = FakeAcp::new(json!({ "prompt": [
        { "update": { "sessionUpdate": "from_the_future", "x": 1 } },
        chunk("agent_message_chunk", "ok"),
    ] }));

    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(text_of(&events), "ok");
    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
}
