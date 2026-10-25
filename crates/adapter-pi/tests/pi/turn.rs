use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::ids::NativeSessionId;
use zenro_contract::usage::{TokenCounts, UsageCompleteness, UsageScope};

use crate::fake_pi::{collect, ended, fake, fake_with, fast_timeouts, group_gone};

#[tokio::test]
async fn a_turn_streams_text_and_reasoning_then_completes() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(false, None);
    let session = request.native_session_id.clone();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert_eq!(
        events[..4],
        [
            AdapterEvent::SessionStarted {
                native_session_id: session.clone(),
                model: "anthropic/claude-fake".into(),
            },
            AdapterEvent::ReasoningDelta("Thinking".into()),
            AdapterEvent::TextDelta("Hel".into()),
            AdapterEvent::TextDelta("lo".into()),
        ]
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );

    let args = fake.args();

    assert_eq!(
        args[..4],
        ["--mode", "rpc", "--session-id", session.0.as_str()]
    );
    assert!(
        !args.iter().any(|arg| arg == "--extension"),
        "no references, no guard"
    );
    assert_eq!(
        fake.logged("cwd").trim(),
        fake.cwd.canonicalize().unwrap().to_str().unwrap()
    );

    let sent: Vec<_> = fake
        .sent()
        .iter()
        .map(|line| line["type"].clone())
        .collect();

    assert_eq!(sent, ["get_state", "prompt", "get_session_stats"]);
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn usage_maps_pi_counts_and_keeps_unknown_unknown() {
    let fake = fake("turn", "text-turn.jsonl");

    let mut request = fake.request(false, Some("opus"));

    request.controls.effort = Some("high".to_owned());

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    let Some(AdapterEvent::Usage(usage)) =
        events.iter().find(|e| matches!(e, AdapterEvent::Usage(_)))
    else {
        panic!("no usage: {events:?}");
    };

    assert_eq!(usage.scope, UsageScope::SelfOnly);
    assert_eq!(usage.completeness, UsageCompleteness::Complete);
    assert_eq!(
        usage.run,
        Some(TokenCounts {
            uncached_input_tokens: 12,
            cache_read_tokens: Some(100),
            cache_write_tokens: Some(40),
            cache_write_5m_tokens: Some(30),
            cache_write_1h_tokens: Some(10),
            output_tokens: 5,
            reported_cost_usd: Some(0.01),
        })
    );
    assert_eq!(
        usage.session,
        Some(TokenCounts {
            uncached_input_tokens: 40,
            cache_read_tokens: Some(300),
            cache_write_tokens: Some(50),
            cache_write_5m_tokens: None,
            cache_write_1h_tokens: None,
            output_tokens: 9,
            reported_cost_usd: Some(0.03),
        })
    );
    assert_eq!(usage.models[0].model, "anthropic/claude-fake");
    assert_eq!(usage.models[0].session, None);
    assert!(matches!(&events[0], AdapterEvent::SessionStarted { model, .. } if model == "opus"));
    assert!(
        fake.args()
            .windows(2)
            .any(|pair| pair == ["--model", "opus"])
    );
    assert!(
        fake.args()
            .windows(2)
            .any(|pair| pair == ["--thinking", "high"])
    );
}

#[tokio::test]
async fn a_provider_error_fails_the_turn_after_settling() {
    let fake = fake("turn", "failed-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("529 overloaded".into()),
        }
    );
}

#[tokio::test]
async fn a_refused_prompt_fails_and_a_handled_one_completes() {
    let refused = fake("refuse", "text-turn.jsonl");
    let handled = fake("handled", "text-turn.jsonl");

    let (_a, mut refused_turn) = refused.start(fast_timeouts(), refused.request(false, None));
    let (_b, mut handled_turn) = handled.start(fast_timeouts(), handled.request(false, None));
    let refused_events = collect(&mut refused_turn).await;
    let handled_events = collect(&mut handled_turn).await;

    assert_eq!(
        refused_events,
        [AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("pi refused the prompt: No API key for anthropic".into()),
        }]
    );
    assert_eq!(
        handled_events,
        [AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }]
    );
}

#[tokio::test]
async fn resuming_needs_pi_to_have_the_saved_session() {
    let missing = fake("turn", "text-turn.jsonl");
    let saved_file = missing.root.path().join("saved.jsonl");

    std::fs::write(&saved_file, "{\"type\":\"session\"}\n").unwrap();

    let saved = fake_with("turn", "text-turn.jsonl", Some(&saved_file));
    let request = missing.request(true, None);
    let NativeSessionId(id) = request.native_session_id.clone();

    let (_a, mut lost) = missing.start(fast_timeouts(), request);
    let (_b, mut kept) = saved.start(fast_timeouts(), saved.request(true, None));
    let lost_events = collect(&mut lost).await;
    let kept_events = collect(&mut kept).await;

    assert_eq!(
        lost_events,
        [AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(format!(
                "pi has no saved session {id}; resuming would lose the earlier context"
            )),
        }]
    );
    assert!(
        !missing.logged("stdin").contains("\"prompt\""),
        "no prompt sent"
    );
    assert_eq!(
        ended(&kept_events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
