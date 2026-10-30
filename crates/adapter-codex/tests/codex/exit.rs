use std::path::PathBuf;
use std::time::Duration;

use crate::fake_codex::{collect, ended, fake, fast_timeouts, group_gone};
use markhor_adapter_codex::{CodexAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus};

#[tokio::test]
async fn silent_exit_after_turn_start_is_unknown() {
    let fake = fake("silent", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(fake.sent().last().unwrap()["method"], "turn/start");
    assert_eq!(events.len(), 2, "SessionStarted then Ended: {events:?}");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some("agent exited without output".into()),
        }
    );
}

#[tokio::test]
async fn exit_mid_turn_fails_and_keeps_output() {
    let fake = fake("crash", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    /* events[1] is the turn id kept for a later cut */
    assert_eq!(events[2], AdapterEvent::TextDelta("Partial".into()));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("agent exited mid-turn".into()),
        }
    );
}

#[tokio::test]
async fn missing_handshake_times_out_failed_and_kills_the_group() {
    let fake = fake("hang", "text-turn.jsonl");

    /* slow process start under load needs headroom */
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no handshake within 5s".into()),
        }
    );
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn silence_after_turn_output_fails_the_turn() {
    let fake = fake("stubborn", "mid-turn.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(1500),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 1.5s".into()),
        }
    );
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn missing_binary_is_reported() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(false, None);

    for binary in ["/nonexistent/markhor/codex", "markhor-no-such-codex-binary"] {
        let adapter = CodexAdapter::new(Some(PathBuf::from(binary)), fast_timeouts());

        let result = adapter.start_turn(request.clone());

        assert!(
            matches!(&result, Err(AdapterError::BinaryNotFound(path)) if path == binary),
            "unexpected result for {binary}"
        );
    }
}

#[tokio::test]
async fn invalid_requests_are_rejected_before_spawn() {
    let fake = fake("turn", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());

    let mut bad_resume = fake.request(true, None);
    bad_resume.native_session_id.0 = "--not-a-thread".into();

    let mut bad_cwd = fake.request(false, None);
    bad_cwd.cwd = "/nonexistent/markhor/cwd".into();

    for request in [bad_resume, bad_cwd] {
        assert!(matches!(
            adapter.start_turn(request),
            Err(AdapterError::InvalidRequest(_))
        ));
    }

    assert!(!fake.log.join("args").exists(), "fake must not be spawned");
}
