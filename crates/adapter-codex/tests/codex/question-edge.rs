use std::time::Duration;

use markhor_adapter_codex::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::fake_codex::{collect, ended, fake, fast_timeouts};
use crate::question::{COMPLETED, picked, reply, wait_for_question};

#[tokio::test]
async fn the_watchdog_waits_while_a_question_is_pending() {
    let fake = fake("turn", "question.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(800),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_question(&mut handle).await;
    tokio::time::sleep(Duration::from_millis(2000)).await;
    reply(&handle, picked(), false).await;

    assert_eq!(*ended(&collect(&mut handle).await), COMPLETED);
}

#[tokio::test]
async fn a_resolved_question_lets_the_watchdog_run_again() {
    let fake = fake("turn", "question-resolved.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(800),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_question(&mut handle).await;

    assert_eq!(
        *ended(&collect(&mut handle).await),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 800ms".into()),
        }
    );
}

#[tokio::test]
async fn interrupt_skips_a_pending_question_then_interrupts() {
    let fake = fake("turn", "question-interrupt.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_question(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;
    let sent = fake.sent();

    assert_eq!(
        sent[4],
        json!({ "id": 102, "error": { "code": -32000, "message": "Skipped in Markhor" } })
    );
    assert_eq!(sent[5]["method"], "turn/interrupt");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
}
