use std::time::Duration;

use markhor_adapter_opencode::Timeouts;
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::CommandId;
use serde_json::{Value, json};

use crate::fake_opencode::fake_with;
use crate::steer::{completed, delivered, hold, inbox, steer, steered};

const SHORT_HOLD: Duration = Duration::from_millis(300);

fn unknown(events: &[AdapterEvent]) -> Vec<CommandId> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::SteerUnknown { command_id, .. } => Some(*command_id),
            _ => None,
        })
        .collect()
}

fn reported_before_the_end(events: &[AdapterEvent]) -> bool {
    let at = |wanted: fn(&AdapterEvent) -> bool| events.iter().position(wanted);
    let unknown = at(|event| matches!(event, AdapterEvent::SteerUnknown { .. }));
    let ended = at(|event| matches!(event, AdapterEvent::Ended { .. }));

    unknown.is_some() && unknown < ended
}

async fn stranded(extra: Value, timeouts: Timeouts) -> (Vec<AdapterEvent>, CommandId, String) {
    let fake = fake_with("stuck-steer-turn", extra);
    let only = steer("stranded");
    let (events, _) = steered(&fake, timeouts, std::slice::from_ref(&only)).await;
    let taken_back = std::fs::read_to_string(fake.log.join("inbox")).unwrap_or_default();

    assert!(delivered(&events).is_empty(), "{events:?}");
    assert!(completed(&events), "{events:?}");

    (
        events,
        only.command_id,
        taken_back.replace(&inbox(&only), "it"),
    )
}

#[tokio::test]
async fn a_steer_post_still_running_at_the_end_is_awaited_then_taken_back() {
    let (events, _, taken_back) = stranded(json!({"steer_delay": 1.5}), hold(SHORT_HOLD)).await;

    assert_eq!(
        taken_back, "deleted it\n",
        "taken back after it was enqueued"
    );
    assert!(unknown(&events).is_empty(), "{events:?}");
}

#[tokio::test]
async fn a_failed_take_back_reports_the_steer_unknown_before_the_end() {
    let (events, command_id, _) = stranded(json!({"cancel": "fail"}), hold(SHORT_HOLD)).await;

    assert_eq!(unknown(&events), [command_id]);
    assert!(reported_before_the_end(&events), "{events:?}");
}

#[tokio::test]
async fn a_steer_post_that_never_answers_reports_the_steer_unknown() {
    let timeouts = Timeouts {
        request: Duration::from_secs(1),
        ..hold(SHORT_HOLD)
    };
    let (events, command_id, _) = stranded(json!({"steer": "hang"}), timeouts).await;

    assert_eq!(unknown(&events), [command_id]);
    assert!(reported_before_the_end(&events), "{events:?}");
}

#[tokio::test]
async fn a_steer_stored_before_a_5xx_is_taken_back_not_left_to_run_twice() {
    let (events, _, taken_back) = stranded(json!({"steer": "fail"}), hold(SHORT_HOLD)).await;

    assert_eq!(taken_back, "deleted it\n", "the stored steer is retracted");
    assert!(unknown(&events).is_empty(), "{events:?}");
}

#[tokio::test]
async fn a_5xx_steer_that_cannot_be_taken_back_is_reported_unknown() {
    let extra = json!({"steer": "fail", "cancel": "fail"});
    let (events, command_id, _) = stranded(extra, hold(SHORT_HOLD)).await;

    assert_eq!(unknown(&events), [command_id]);
}

#[tokio::test]
async fn a_5xx_steer_that_then_runs_is_still_delivered_once() {
    let fake = fake_with("held-steer-turn", json!({"steer": "fail"}));
    let only = steer("runs anyway");
    let (events, _) = steered(&fake, hold(SHORT_HOLD * 10), std::slice::from_ref(&only)).await;

    assert_eq!(delivered(&events), [only.command_id], "{events:?}");
    assert!(unknown(&events).is_empty(), "{events:?}");
}

#[tokio::test]
async fn a_hung_post_and_take_back_share_one_request_deadline() {
    let fake = fake_with(
        "stuck-steer-turn",
        json!({"steer": "hang", "cancel_delay": 30.0}),
    );
    let timeouts = Timeouts {
        request: Duration::from_secs(1),
        ..hold(SHORT_HOLD)
    };
    let (_, waited) = steered(&fake, timeouts, &[steer("stranded")]).await;

    assert!(waited < Duration::from_millis(1600), "waited {waited:?}");
}
