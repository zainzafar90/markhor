use serde_json::json;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::event::Usage;
use zenro_contract::ids::NativeSessionId;

use crate::fake_opencode::{collect, ended, fake, fast_timeouts, session_of, text_of};

#[tokio::test]
async fn text_turn_streams_deltas_usage_and_one_completed_end() {
    let fake = fake("text-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(
        events,
        vec![
            AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId("ses_fake1".into()),
                model: "unknown".into(),
            },
            AdapterEvent::ReasoningDelta("The user wants".into()),
            AdapterEvent::ReasoningDelta(" a greeting.".into()),
            AdapterEvent::TextDelta("Hello".into()),
            AdapterEvent::TextDelta(" there".into()),
            AdapterEvent::TextDelta("!".into()),
            AdapterEvent::Usage(Usage {
                input_tokens: 18,
                output_tokens: 12,
                cache_read_tokens: Some(400),
                cache_write_tokens: Some(20),
            }),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                error: None,
            },
        ]
    );
}

#[tokio::test]
async fn turn_starts_a_protected_server_and_queues_the_prompt() {
    let fake = fake("text-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    collect(&mut handle).await;

    let args: Vec<String> = fake.logged("args").lines().map(str::to_owned).collect();
    let env: serde_json::Value = serde_json::from_str(&fake.logged("env")).unwrap();
    let cwd = fake.cwd.display().to_string();
    let created = fake.calls("POST", "/api/session");
    let prompts = fake.calls("POST", "/api/session/ses_fake1/prompt");

    assert_eq!(args[0], "serve");
    assert_eq!(
        args[1..],
        ["--port", args[2].as_str(), "--hostname", "127.0.0.1"]
    );
    assert_eq!(env, json!({"set": true, "same": true, "client": "zenro"}));
    assert_eq!(created[0]["body"], json!({"location": {"directory": cwd}}));
    assert_eq!(prompts.len(), 1);
    assert_eq!(
        prompts[0]["body"],
        json!({"text": "Say hello", "delivery": "queue"})
    );
    assert_eq!(prompts[0]["directory"], json!(cwd));
}

#[tokio::test]
async fn resume_uses_the_existing_session_and_sets_the_model() {
    let fake = fake("text-turn");
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId("ses_existing7".into());
    request.model = Some("opencode/big".into());

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert_eq!(
        events[0],
        AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId("ses_existing7".into()),
            model: "opencode/big".into(),
        }
    );
    assert!(fake.calls("POST", "/api/session").is_empty());
    assert_eq!(
        fake.calls("POST", "/api/session/ses_existing7/model")[0]["body"],
        json!({"model": {"providerID": "opencode", "id": "big"}})
    );
    assert_eq!(
        fake.calls("POST", "/api/session/ses_existing7/prompt")
            .len(),
        1
    );
    assert_eq!(text_of(&events), "Hello there!");
}

#[tokio::test]
async fn tool_parts_become_calls_and_results() {
    let fake = fake("tool-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;
    let tool = |call: &str| format!("msg_a_ses_fake1:{call}");

    assert_eq!(
        events[1..5],
        [
            AdapterEvent::ToolCall {
                tool_id: tool("call_1"),
                name: "read".into(),
                input: r#"{"path":"/tmp/probe/a.txt"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: tool("call_1"),
                is_error: false,
                output: "line one\nline two".into(),
            },
            AdapterEvent::ToolCall {
                tool_id: tool("call_2"),
                name: "bash".into(),
                input: r#"{"command":"false"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: tool("call_2"),
                is_error: true,
                output: "exit status 1".into(),
            },
        ]
    );
    assert_eq!(text_of(&events), "Done.");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn permission_requests_are_rejected_and_shown_as_failed_results() {
    let fake = fake("permission-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;
    let replies = fake.calls("POST", "/api/session/ses_fake1/permission/per_1/reply");

    assert_eq!(
        replies[0]["body"],
        json!({"decision": "reject", "message": "Zenro has no approvals yet"})
    );

    let results: Vec<&AdapterEvent> = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::ToolResult { .. }))
        .collect();

    assert_eq!(
        results,
        [&AdapterEvent::ToolResult {
            tool_id: "msg_a_ses_fake1:call_1".into(),
            is_error: true,
            output: "Rejected permission request (bash): Zenro has no approvals yet".into(),
        }]
    );
    assert_eq!(text_of(&events), "I could not run it.");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn error_event_fails_the_turn_with_its_message() {
    let fake = fake("error-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(session_of(&events), "ses_fake1");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("Invalid API key".into()),
        }
    );
}
