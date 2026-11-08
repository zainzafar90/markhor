use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;
use serde_json::{Value, json};

use crate::fake_opencode::{collect, ended, fake_with, fast_timeouts};

async fn end_of(error: Value) -> (Option<EndReason>, TurnEndStatus, String) {
    let fake = fake_with("provider-error-turn", json!({ "error": error }));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    let reasons: Vec<EndReason> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::EndReason(reason) => Some(*reason),
            _ => None,
        })
        .collect();

    let AdapterEvent::Ended { status, error } = ended(&events).clone() else {
        unreachable!("ended returns Ended");
    };

    assert!(reasons.len() <= 1, "{events:?}");

    assert!(
        matches!(events.iter().rev().nth(1), Some(AdapterEvent::EndReason(_)))
            || reasons.is_empty(),
        "the reason sits right before Ended: {events:?}"
    );

    (reasons.first().copied(), status, error.unwrap_or_default())
}

#[tokio::test]
async fn provider_failures_end_with_their_class_and_never_completed() {
    let cases = [
        (
            json!({"type": "provider.rate-limit", "message": "Too many requests", "status": 429}),
            EndReason::RateLimit,
            "rate limiting",
        ),
        (
            json!({"type": "provider.quota", "message": "Weekly limit reached", "status": 429}),
            EndReason::UsageLimit,
            "Usage limit",
        ),
        (
            json!({"type": "provider.free-limit", "message": "Free usage limit reached"}),
            EndReason::UsageLimit,
            "Usage limit",
        ),
        (
            json!({"type": "provider.auth", "message": "Invalid API key"}),
            EndReason::SignedOut,
            "opencode auth login",
        ),
        (
            json!({"type": "provider.internal", "message": "Overloaded", "status": 529}),
            EndReason::Overloaded,
            "overloaded",
        ),
        (
            json!({"type": "provider.invalid-request", "message": "prompt is too long: 210000 tokens > 200000 maximum", "classification": "context-overflow"}),
            EndReason::ContextFull,
            "context window",
        ),
    ];

    for (error, reason, wording) in cases {
        let provider = error["message"].as_str().unwrap_or_default().to_owned();
        let (seen, status, message) = end_of(error).await;

        assert_eq!(seen, Some(reason), "{message}");
        assert_eq!(status, TurnEndStatus::Failed, "{message}");
        assert!(message.contains(wording), "{message}");
        assert!(message.contains(&provider), "{message}");
    }
}

#[tokio::test]
async fn an_aborted_message_is_interrupted_not_failed() {
    let (seen, status, _) =
        end_of(json!({"type": "MessageAbortedError", "message": "aborted"})).await;

    assert_eq!(
        (seen, status),
        (Some(EndReason::Aborted), TurnEndStatus::Interrupted)
    );
}

#[tokio::test]
async fn an_unclassified_failure_keeps_its_text_and_no_reason() {
    let (seen, status, message) =
        end_of(json!({"type": "provider.transport", "message": "socket hang up"})).await;

    assert_eq!((seen, status), (None, TurnEndStatus::Failed));
    assert_eq!(message, "socket hang up");
}
