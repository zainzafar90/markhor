use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::context_window::ContextFill;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::EndReason;
use markhor_contract::usage::{ModelUsage, TokenCounts, Usage, UsageCompleteness, UsageScope};

#[tokio::test]
async fn text_turn_streams_deltas_usage_and_one_completed_end() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(false, None);
    let session = request.native_session_id.clone();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    let text: String = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::TextDelta(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(text, "Hello there!");

    assert_eq!(
        events,
        vec![
            AdapterEvent::SessionStarted {
                native_session_id: session,
                model: "claude-haiku-4-5-20251001".into(),
            },
            AdapterEvent::McpSnapshot(Vec::new()),
            AdapterEvent::ReasoningDelta("The user wants".into()),
            AdapterEvent::ReasoningDelta(" a greeting.".into()),
            AdapterEvent::TextDelta("Hello".into()),
            AdapterEvent::TextDelta(" there".into()),
            AdapterEvent::TextDelta("!".into()),
            AdapterEvent::Usage(golden_usage()),
            AdapterEvent::Context(ContextFill {
                used_tokens: 18 + 3_719 + 49_648 + 12,
                window_tokens: Some(200_000),
            }),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                error: None,
            },
        ]
    );
}

#[tokio::test]
async fn a_spawned_turn_reports_its_process_group() {
    let fake = fake("replay", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let _ = collect(&mut handle).await;

    let leader = u32::try_from(fake.logged_pid("pid")).unwrap();

    assert_eq!(handle.process_group, Some(leader));
}

#[tokio::test]
async fn tool_turn_reports_calls_and_results() {
    let fake = fake("replay", "tool-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        events[2..6],
        [
            AdapterEvent::ToolCall {
                tool_id: "toolu_01".into(),
                name: "Bash".into(),
                input: r#"{"command":"ls","description":"List files"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: "toolu_01".into(),
                is_error: false,
                output: "a.txt\nb.txt".into(),
            },
            AdapterEvent::ToolCall {
                tool_id: "toolu_02".into(),
                name: "Write".into(),
                input: r#"{"content":"x","file_path":"/tmp/probe/c.txt"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: "toolu_02".into(),
                is_error: true,
                output: "Claude requested permissions to write to /tmp/probe/c.txt, but you haven't granted it yet.".into(),
            },
        ]
    );

    assert_eq!(events[6], AdapterEvent::TextDelta("Two files.".into()));

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn a_usage_limit_error_result_fails_with_its_reason_and_old_style_reset() {
    let fake = fake("replay", "error-result.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("Claude usage limit reached. It resets at 2025-10-09T08:53:20Z.".into()),
        }
    );

    assert!(events.contains(&AdapterEvent::EndReason(EndReason::UsageLimit)));
}

#[tokio::test]
async fn a_cli_error_message_is_not_stored_as_a_reply() {
    let fake = fake("replay", "error-result.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::TextDelta(_))),
        "{events:?}"
    );
}

#[tokio::test]
async fn session_id_mismatch_fails_before_any_output() {
    let fake = fake("replay", "session-mismatch.jsonl");
    let request = fake.request(false, None);
    let NativeSessionId(expected) = request.native_session_id.clone();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    let AdapterEvent::Ended { status, error } = ended(&events) else {
        unreachable!();
    };

    assert_eq!(events.len(), 1, "no events after the mismatch: {events:?}");
    assert_eq!(*status, TurnEndStatus::Failed);

    assert_eq!(
        error.as_deref(),
        Some(
            format!(
                "session id mismatch: expected {expected}, got 0190f0a0-dead-7000-8000-00000000beef"
            )
            .as_str()
        )
    );
}

fn golden_usage() -> Usage {
    let counts = TokenCounts {
        uncached_input_tokens: 18,
        cache_read_tokens: Some(49648),
        cache_write_tokens: Some(3719),
        cache_write_5m_tokens: None,
        cache_write_1h_tokens: None,
        output_tokens: 12,
        reported_cost_usd: Some(0.0145),
    };

    Usage {
        scope: UsageScope::Tree,
        completeness: UsageCompleteness::Complete,
        run: Some(TokenCounts {
            cache_write_5m_tokens: Some(19),
            cache_write_1h_tokens: Some(3700),
            ..counts
        }),
        session: Some(counts),
        models: vec![ModelUsage {
            model: "claude-haiku-4-5-20251001".into(),
            run: Some(counts),
            session: Some(counts),
        }],
    }
}

#[tokio::test]
async fn a_non_utf8_byte_in_one_line_does_not_end_the_turn() {
    let fake = fake("replay", "bad-byte-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(events.contains(&AdapterEvent::TextDelta("Hello".into())));

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
