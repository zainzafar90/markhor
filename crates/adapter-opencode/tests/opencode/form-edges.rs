use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::approval::{assert_completed, calls_eventually};
use crate::fake_opencode::{collect, ended, fake, fake_with, fast_timeouts};
use crate::form::{SKIP, answer, questions, reply_bodies, wait_for_question};
use crate::steer::steer;

const LIST: &str = "/api/session/ses_fake1/form";

#[tokio::test]
async fn interrupt_cancels_a_pending_form_then_interrupts() {
    let fake = fake("form-interrupt-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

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

    let requests = fake.requests();
    let position = |method: &str, path: &str| {
        requests
            .iter()
            .position(|request| request["method"] == method && request["path"] == path)
            .unwrap()
    };

    assert!(
        position("DELETE", SKIP) < position("POST", "/api/session/ses_fake1/interrupt"),
        "the cancel must precede the interrupt"
    );
    assert!(reply_bodies(&fake).is_empty());
}

#[tokio::test]
async fn a_reconnect_does_not_surface_a_form_twice() {
    let fake = fake("form-drop-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_question(&mut handle).await;

    /* the fake re-announces and lists it */
    calls_eventually(&fake, "GET", "/api/event", 2).await;
    calls_eventually(&fake, "GET", LIST, 1).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    answer(&handle, false).await;

    let events = collect(&mut handle).await;

    assert_eq!(questions(&events), 0);
    assert_completed(&events);
    assert_eq!(fake.calls("GET", LIST).len(), 1);
    assert_eq!(reply_bodies(&fake).len(), 1);
}

#[tokio::test]
async fn a_form_sent_while_the_stream_was_down_is_recovered() {
    let fake = fake("form-missed-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let asked = wait_for_question(&mut handle).await;

    assert!(matches!(
        asked,
        AdapterEvent::QuestionAsked { ref native_id, .. } if native_id == "frm_1"
    ));
    assert_eq!(fake.calls("GET", LIST).len(), 1);

    answer(&handle, false).await;
    assert_completed(&collect(&mut handle).await);
    assert_eq!(reply_bodies(&fake).len(), 1);
}

#[tokio::test]
async fn a_skip_opencode_never_received_holds_the_steer_back() {
    let fake = fake_with("form-turn", json!({"reply_fail": "form"}));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_question(&mut handle).await;
    answer(&handle, true).await;
    handle.steers.send(steer("do this instead")).await.unwrap();
    tokio::time::sleep(Duration::from_millis(800)).await;

    let posted = std::fs::read_to_string(fake.log.join("order")).unwrap_or_default();

    assert!(!posted.contains("steer"), "{posted}");

    handle.request_interrupt();
    collect(&mut handle).await;
}
