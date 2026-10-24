use serde_json::json;

use crate::fake_codex::{FAKE_THREAD, collect, ended, fake, fast_timeouts};
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::event::Usage;
use zenro_contract::ids::NativeSessionId;

#[tokio::test]
async fn text_turn_streams_deltas_usage_and_one_completed_end() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(false, None);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert_eq!(
        events,
        vec![
            AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId(FAKE_THREAD.into()),
                model: "gpt-5.5-codex".into(),
            },
            AdapterEvent::ReasoningDelta("The user wants".into()),
            AdapterEvent::ReasoningDelta(" a greeting.".into()),
            AdapterEvent::TextDelta("Hello".into()),
            AdapterEvent::TextDelta(" there".into()),
            AdapterEvent::TextDelta("!".into()),
            AdapterEvent::Usage(Usage {
                input_tokens: 13747,
                output_tokens: 90,
                cache_read_tokens: Some(11008),
                cache_write_tokens: None,
            }),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                error: None,
            },
        ]
    );
}

#[tokio::test]
async fn first_turn_starts_a_thread_then_the_turn_in_order() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(false, Some("gpt-5.5-codex"));
    let cwd = request.cwd.clone();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let sent = fake.sent();
    let methods: Vec<&str> = sent
        .iter()
        .map(|line| line["method"].as_str().unwrap())
        .collect();

    assert_eq!(
        methods,
        ["initialize", "initialized", "thread/start", "turn/start"]
    );
    assert_eq!(sent[2]["params"], json!({ "cwd": cwd }));
    assert_eq!(sent[3]["params"]["threadId"], FAKE_THREAD);
    assert_eq!(sent[3]["params"]["input"][0]["text"], "Say hello");
    assert_eq!(sent[3]["params"]["cwd"], cwd.as_str());
    assert_eq!(sent[3]["params"]["model"], "gpt-5.5-codex");
    assert_eq!(fake.logged("args").trim(), "app-server");
}

#[tokio::test]
async fn resume_sends_thread_resume_with_the_given_id() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(true, None);
    let session = request.native_session_id.clone();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    let sent = fake.sent();

    assert_eq!(sent[2]["method"], "thread/resume");
    assert_eq!(sent[2]["params"]["threadId"], session.0.as_str());
    assert_eq!(sent[3]["params"]["threadId"], session.0.as_str());
    assert!(matches!(
        &events[0],
        AdapterEvent::SessionStarted { native_session_id, .. } if *native_session_id == session
    ));
}

#[tokio::test]
async fn tool_items_report_calls_and_results() {
    let fake = fake("turn", "tool-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    let call = |id: &str, name: &str, input: &str| AdapterEvent::ToolCall {
        tool_id: id.into(),
        name: name.into(),
        input: input.into(),
    };
    let result = |id: &str, is_error: bool, output: &str| AdapterEvent::ToolResult {
        tool_id: id.into(),
        is_error,
        output: output.into(),
    };

    assert_eq!(
        events[1..7],
        [
            call(
                "call_1",
                "commandExecution",
                r#"{"command":"ls","cwd":"/w"}"#
            ),
            result("call_1", false, "a.txt\nb.txt"),
            call(
                "call_2",
                "fileChange",
                r#"{"changes":[{"kind":"add","path":"/w/c.txt"}]}"#
            ),
            result("call_2", true, ""),
            call(
                "call_3",
                "mcpToolCall",
                r#"{"arguments":{"q":"bug"},"server":"linear","tool":"search"}"#
            ),
            result("call_3", false, "2 issues"),
        ]
    );
    assert_eq!(events[7], AdapterEvent::TextDelta("Two files.".into()));
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn approval_requests_are_declined_and_reported_failed() {
    let fake = fake("approval", "approval.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        fake.sent()[4],
        json!({ "id": 100, "result": { "decision": "decline" } })
    );
    assert_eq!(
        events[1..3],
        [
            AdapterEvent::ToolCall {
                tool_id: "call-1".into(),
                name: "commandExecution".into(),
                input: r#"{"command":"rm -rf /tmp/zenro-x"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: "call-1".into(),
                is_error: true,
                output: "Declined: Zenro has no approvals UI yet.".into(),
            },
        ]
    );
    assert_eq!(events.len(), 4, "one result per item: {events:?}");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn failed_turn_ends_failed_with_codex_error() {
    let fake = fake("turn", "failed-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("You've hit your usage limit.".into()),
        }
    );
}
