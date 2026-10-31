use serde_json::json;

use crate::fake_codex::{FAKE_THREAD, collect, ended, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::context_window::ContextFill;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};

#[tokio::test]
async fn text_turn_streams_deltas_usage_and_one_completed_end() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(false, None);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert_eq!(handle.process_group, Some(fake.logged_pid("pid") as u32));

    assert_eq!(
        events,
        vec![
            AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId(FAKE_THREAD.into()),
                model: "gpt-5.5-codex".into(),
            },
            AdapterEvent::NativeTurn {
                turn_ref: "turn-1".into(),
            },
            AdapterEvent::ReasoningDelta("The user wants".into()),
            AdapterEvent::ReasoningDelta(" a greeting.".into()),
            AdapterEvent::TextDelta("Hello".into()),
            AdapterEvent::TextDelta(" there".into()),
            AdapterEvent::TextDelta("!".into()),
            AdapterEvent::Usage(Usage {
                scope: UsageScope::SelfOnly,
                completeness: UsageCompleteness::ChildrenUnknown,
                run: Some(golden_counts()),
                session: Some(golden_counts()),
                models: Vec::new(),
            }),
            AdapterEvent::Context(ContextFill {
                used_tokens: 13_837,
                window_tokens: Some(258_400),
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
    let request = fake.request(true, Some("gpt-5.5"));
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
async fn a_cold_resume_skips_the_thread_history_markhor_never_reads() {
    let fake = fake("turn", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(true, Some("gpt-5.5")));

    collect(&mut handle).await;

    assert_eq!(fake.sent()[2]["params"]["excludeTurns"], true);
}

#[tokio::test]
async fn every_turn_asks_for_reasoning_summaries_so_thinking_streams() {
    let fake = fake("turn", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    collect(&mut handle).await;

    assert_eq!(fake.sent()[3]["params"]["summary"], "auto");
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
        events[2..8],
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

    assert_eq!(events[8], AdapterEvent::TextDelta("Two files.".into()));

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

fn golden_counts() -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: 2739,
        cache_read_tokens: Some(11008),
        output_tokens: 90,
        ..TokenCounts::default()
    }
}
