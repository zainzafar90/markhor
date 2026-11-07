use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision, TurnEndStatus};
use serde_json::json;

use crate::approval::{REPLY, assert_completed, calls_eventually, decide, wait_for_approval};
use crate::fake_opencode::{FakeOpenCode, collect, ended, fake, fake_with, fast_timeouts};
use crate::form::questions;
use crate::steer::{hold, steer};

const CANCEL: &str = "?message=Markhor%20can%27t%20answer%20questions%20yet";

fn approvals(events: &[AdapterEvent]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::ApprovalRequested { .. }))
        .count()
}

#[tokio::test]
async fn questions_are_cancelled_without_an_approval() {
    let fake = fake("question-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(approvals(&events), 0);
    assert_eq!(questions(&events), 0, "a boolean field can't be shown");
    assert_completed(&events);

    for form in ["que_1", "frm_1"] {
        let path = format!("/api/session/ses_fake1/form/{form}{CANCEL}");

        assert_eq!(calls_eventually(&fake, "DELETE", &path, 1).await.len(), 1);
    }
}

#[tokio::test]
async fn interrupt_denies_pending_approvals_then_interrupts() {
    let fake = fake("approval-interrupt-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_approval(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );

    let paths: Vec<String> = fake
        .requests()
        .iter()
        .filter(|request| request["method"] == "POST")
        .map(|request| request["path"].as_str().unwrap().to_owned())
        .collect();
    let interrupt = "/api/session/ses_fake1/interrupt";

    assert_eq!(
        paths
            .iter()
            .filter(|path| path.as_str() == interrupt)
            .count(),
        1
    );
    let rejected = paths.iter().position(|path| path == REPLY).unwrap();
    let interrupted = paths.iter().position(|path| path == interrupt).unwrap();

    assert!(rejected < interrupted, "reject must precede the interrupt");
    assert_eq!(
        fake.calls("POST", REPLY)[0]["body"],
        json!({"decision": "reject", "message": "Denied in Markhor"})
    );
}

#[tokio::test]
async fn a_reconnect_does_not_surface_an_approval_twice() {
    let fake = fake("approval-drop-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_approval(&mut handle).await;

    /* the fake re-announces it after resubscribing */
    calls_eventually(&fake, "GET", "/api/event", 2).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    decide(&handle, true).await;

    let events = collect(&mut handle).await;

    assert_eq!(approvals(&events), 0);
    assert_completed(&events);
    assert_eq!(fake.calls("GET", "/api/event").len(), 2);
    assert_eq!(fake.calls("POST", REPLY).len(), 1);
}

#[tokio::test]
async fn an_ask_sent_while_the_stream_was_down_is_recovered() {
    let fake = fake("approval-missed-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let asked = wait_for_approval(&mut handle).await;

    assert!(matches!(
        asked,
        AdapterEvent::ApprovalRequested { ref native_id, .. } if native_id == "per_1"
    ));
    assert_eq!(
        fake.calls("GET", "/api/session/ses_fake1/permission").len(),
        1
    );

    decide(&handle, true).await;

    let events = collect(&mut handle).await;

    assert_completed(&events);
    assert_eq!(
        fake.calls("POST", REPLY)[0]["body"],
        json!({"decision": "once"})
    );
}

#[tokio::test]
async fn a_queued_deny_reaches_opencode_before_the_steer() {
    let fake = fake_with("permission-turn", json!({"reply_delay": 0.3}));
    let (_adapter, mut handle) = fake.start(hold(Duration::from_millis(300)), fake.request());

    wait_for_approval(&mut handle).await;
    handle.decisions.try_send(deny()).unwrap();
    handle.steers.try_send(steer("do this instead")).unwrap();

    let events = collect(&mut handle).await;

    assert_completed(&events);
    assert_eq!(fake.logged("order"), "permission\nsteer\n");
}

fn order_log(fake: &FakeOpenCode) -> String {
    std::fs::read_to_string(fake.log.join("order")).unwrap_or_default()
}

#[tokio::test]
async fn a_deny_opencode_never_received_holds_the_steer_back() {
    let fake = fake_with("permission-turn", json!({"reply_fail": "permission"}));
    let (_adapter, mut handle) = fake.start(hold(Duration::from_secs(1)), fake.request());

    wait_for_approval(&mut handle).await;
    handle.decisions.try_send(deny()).unwrap();
    handle.steers.try_send(steer("do this instead")).unwrap();
    tokio::time::sleep(Duration::from_millis(800)).await;

    assert_eq!(
        order_log(&fake),
        "",
        "no steer while the deny is undelivered"
    );

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(!order_log(&fake).contains("steer"), "{events:?}");
}

#[tokio::test]
async fn a_deny_that_landed_despite_an_error_releases_the_steer() {
    let extra = json!({"reply_fail": "permission", "reply_landed": ["per_1"]});
    let fake = fake_with("permission-slow-turn", extra);
    let (_adapter, mut handle) = fake.start(hold(Duration::from_millis(300)), fake.request());

    wait_for_approval(&mut handle).await;
    handle.decisions.try_send(deny()).unwrap();
    handle.steers.try_send(steer("do this instead")).unwrap();

    let events = collect(&mut handle).await;

    assert_completed(&events);
    assert!(order_log(&fake).ends_with("steer\n"), "{events:?}");
}

fn deny() -> ApprovalDecision {
    ApprovalDecision {
        native_id: "per_1".into(),
        answer: ApprovalAnswer::Deny,
    }
}
