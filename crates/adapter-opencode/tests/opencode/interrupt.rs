use std::time::Instant;

use serde_json::json;
use zenro_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};

use crate::fake_opencode::{
    collect, ended, fake, fake_with, fast_timeouts, group_gone, process_gone, wait_for_text,
};

#[tokio::test]
async fn interrupt_calls_the_session_interrupt_endpoint() {
    let fake = fake("interrupt-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_text(&mut handle).await;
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
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}

#[tokio::test]
async fn ignored_interrupt_still_ends_after_the_grace() {
    let fake = fake("stubborn-turn");
    let timeouts = fast_timeouts();

    let (_adapter, mut handle) = fake.start(timeouts, fake.request());

    wait_for_text(&mut handle).await;

    let asked = Instant::now();

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(asked.elapsed() >= timeouts.interrupt_grace);
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}

#[tokio::test]
async fn dropping_the_adapter_kills_the_server_group_and_grandchild() {
    let fake = fake_with("stubborn-turn", json!({"grandchild": true}));
    let adapter = fake.adapter(fast_timeouts());

    let mut handle = adapter.start_turn(fake.request()).unwrap();

    wait_for_text(&mut handle).await;
    drop(adapter);

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: Some("adapter shut down".into()),
        }
    );
    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "server group survived"
    );
    assert!(
        process_gone(fake.logged_pid("grandchild")).await,
        "grandchild survived"
    );
}
