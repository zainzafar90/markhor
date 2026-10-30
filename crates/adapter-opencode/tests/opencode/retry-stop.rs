use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake_with, fast_timeouts};

#[tokio::test]
async fn retry_exhaustion_cancels_work_even_when_the_prompt_reply_never_settles() {
    let fake = fake_with("retry-storm-turn", json!({ "prompt_reply_delay": 5.0 }));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
    assert_eq!(fake.logged("interrupt-result"), "true");
}

#[tokio::test]
async fn retry_exhaustion_waits_for_delivery_and_confirmed_native_cancellation() {
    let fake = fake_with(
        "retry-storm-turn",
        json!({ "prompt_reply_delay": 0.8, "interrupt_delay": 0.3 }),
    );
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
    assert_eq!(fake.logged("interrupt-result"), "true");
}

#[tokio::test]
async fn retry_exhaustion_remains_unknown_when_native_cancellation_is_not_confirmed() {
    let fake = fake_with(
        "retry-storm-turn",
        json!({ "prompt_reply_delay": 0.8, "interrupt_result": false }),
    );
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            ..
        }
    ));
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}
