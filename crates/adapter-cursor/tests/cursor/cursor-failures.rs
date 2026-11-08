use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;

use crate::fake_cursor::{collect, ended, fake, fast_timeouts, group_gone};

fn end_error(events: &[AdapterEvent]) -> (TurnEndStatus, String) {
    match ended(events) {
        AdapterEvent::Ended { status, error } => (*status, error.clone().unwrap_or_default()),
        other => panic!("not an end: {other:?}"),
    }
}

#[tokio::test]
async fn signed_out_is_a_failed_turn_with_its_class() {
    let fake = fake("auth", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let (status, error) = end_error(&events);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.contains("exited with status 1"), "{error}");
    assert!(events.contains(&AdapterEvent::EndReason(EndReason::SignedOut)));
}

#[tokio::test]
async fn an_error_result_is_classified_from_its_text() {
    let fake = fake("turn", "error-result.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(end_error(&events).0, TurnEndStatus::Failed);
    assert!(events.contains(&AdapterEvent::EndReason(EndReason::RateLimit)));
}

#[tokio::test]
async fn an_exit_after_output_with_no_result_is_unknown_with_the_exit_status() {
    let fake = fake("crash", "mid-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let (status, error) = end_error(&events);

    assert_eq!(status, TurnEndStatus::Unknown);
    assert!(error.contains("agent exited mid-turn"), "{error}");
    assert!(error.contains("exited with status 1"), "{error}");
}

#[tokio::test]
async fn silence_with_no_output_is_unknown_so_the_queue_pauses() {
    let fake = fake("silent", "mid-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let (status, _) = end_error(&collect(&mut handle).await);

    assert_eq!(status, TurnEndStatus::Unknown);
}

#[tokio::test]
async fn stderr_is_redacted_and_bad_bytes_do_not_stop_the_drain() {
    let fake = fake("broken", "mid-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let (_, error) = end_error(&events);

    assert!(error.contains("agent stderr:"), "{error}");
    assert!(error.contains("bad model"), "{error}");
}

#[tokio::test]
async fn a_silent_agent_is_cut_off_by_the_watchdog_and_its_group_dies() {
    let fake = fake("hang", "mid-turn.jsonl");
    let mut timeouts = fast_timeouts();

    timeouts.handshake = std::time::Duration::from_millis(400);

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));
    let (status, error) = end_error(&collect(&mut handle).await);

    assert_eq!(status, TurnEndStatus::Unknown);
    assert!(error.contains("no handshake within"), "{error}");
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn a_pipe_a_detached_tool_keeps_open_cannot_hold_the_run() {
    let fake = fake("leak", "mid-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let collected = tokio::time::timeout(Duration::from_secs(10), collect(&mut handle)).await;

    if let Ok(pid) = fake.logged("flooder").trim().parse::<i32>() {
        /* SAFETY: the fake's own tool */
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }

    let events = collected.expect("a leaked pipe held the run open");

    assert_eq!(end_error(&events).0, TurnEndStatus::Unknown);
}
