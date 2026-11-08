use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;

use crate::fake_pi::{collect, ended, fake, fast_timeouts};

fn reasons(events: &[AdapterEvent]) -> Vec<EndReason> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::EndReason(reason) => Some(*reason),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn an_overloaded_provider_is_classified_so_the_chat_says_why() {
    let fake = fake("turn", "failed-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(reasons(&events), [EndReason::Overloaded]);
    assert_eq!(
        events[events.len() - 2],
        AdapterEvent::EndReason(EndReason::Overloaded),
        "the reason comes right before Ended"
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_rate_limit_error_with_a_cut_emoji_still_fails_the_turn_as_rate_limited() {
    let fake = fake("turn", "rate-limited-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(reasons(&events), [EndReason::RateLimit]);
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("429 rate_limit_error: slow down \u{fffd}".into()),
        }
    );
}

#[tokio::test]
async fn a_missing_api_key_refusal_reads_as_signed_out() {
    let fake = fake("refuse", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(reasons(&events), [EndReason::SignedOut]);
}

#[tokio::test]
async fn a_prompt_refused_without_an_id_fails_at_once_instead_of_waiting_out_the_watchdog() {
    let fake = fake("idless", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended { status: TurnEndStatus::Failed, error: Some(error) }
                if error.contains("Agent is busy")
        ),
        "{events:?}"
    );
}

#[tokio::test]
async fn a_final_message_with_nulls_and_a_lone_surrogate_still_ends_the_turn() {
    let fake = fake("turn", "lenient-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(
        events.contains(&AdapterEvent::TextDelta("Hi \u{fffd}".into())),
        "{events:?}"
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
