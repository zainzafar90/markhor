use std::time::Duration;

use markhor_adapter_claude::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::approval::{completed, controls, deny};
use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use crate::question::{reply, wait_for_question};

#[tokio::test]
async fn unparseable_questions_are_denied_at_once_without_a_card() {
    let fake = fake("approve", "question-unparseable.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    let events = collect(&mut handle).await;

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::QuestionAsked { .. })),
        "{events:?}"
    );
    assert_eq!(*ended(&events), completed());
    assert_eq!(
        controls(&fake),
        [deny("req-q", "Markhor can't answer questions yet")]
    );
}

#[tokio::test]
async fn the_silence_watchdog_waits_while_a_question_is_pending() {
    let fake = fake("approve", "question-ask.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(200),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_question(&mut handle).await;
    tokio::time::sleep(timeouts.silence * 5).await;
    reply(&handle, Vec::new(), true).await;

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
}

#[tokio::test]
async fn interrupt_while_a_question_is_pending_denies_then_interrupts() {
    let fake = fake("approve-wait", "question-ask.jsonl");
    let request = fake.request(false, None);
    let interrupt_id = format!("markhor-interrupt-{}", request.run_id);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    wait_for_question(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert_eq!(
        controls(&fake),
        [
            deny("req-q", "Denied in Markhor"),
            json!({
                "type": "control_request",
                "request_id": interrupt_id,
                "request": { "subtype": "interrupt" },
            }),
        ]
    );
}
