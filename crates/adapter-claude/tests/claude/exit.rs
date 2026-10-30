use std::path::PathBuf;
use std::time::Duration;

use crate::fake_claude::{collect, ended, fake, fast_timeouts, group_gone};
use markhor_adapter_claude::{ClaudeAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus};

#[tokio::test]
async fn silent_exit_after_the_prompt_is_unknown() {
    let fake = fake("silent", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(events.len(), 1);
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some("agent exited without output (exited with status 0)".into()),
        }
    );
}

#[tokio::test]
async fn unread_prompt_fails() {
    let fake = fake("deaf", "text-turn.jsonl");
    let mut request = fake.request(false, None);

    /* larger than any pipe buffer */
    request.text = "x".repeat(1 << 20);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("prompt never reached the agent (exited with status 0)".into()),
        }
    );
}

#[tokio::test]
async fn exit_mid_stream_fails_and_keeps_output() {
    let fake = fake("replay", "mid-stream.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(events[1], AdapterEvent::TextDelta("Partial".into()));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("agent exited mid-turn (exited with status 0)".into()),
        }
    );
}

#[tokio::test]
async fn missing_init_times_out_unknown_and_kills_the_group() {
    let fake = fake("hang", "text-turn.jsonl");
    let timeouts = Timeouts {
        init: Duration::from_secs(3),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some("no init frame within 3s".into()),
        }
    );
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn silence_after_init_fails_the_turn() {
    let fake = fake("stubborn", "mid-stream.jsonl");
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
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(false, None);

    for binary in [
        "/nonexistent/markhor/claude",
        "markhor-no-such-claude-binary",
    ] {
        let adapter = ClaudeAdapter::new(Some(PathBuf::from(binary)), fast_timeouts());

        let result = adapter.start_turn(request.clone());

        assert!(
            matches!(&result, Err(AdapterError::BinaryNotFound(path)) if path == binary),
            "unexpected result for {binary}"
        );
    }
}

#[tokio::test]
async fn invalid_requests_are_rejected_before_spawn() {
    let fake = fake("replay", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());

    let mut bad_session = fake.request(false, None);
    bad_session.native_session_id.0 = "--dangerously-skip-permissions".into();

    let mut bad_cwd = fake.request(false, None);
    bad_cwd.cwd = "/nonexistent/markhor/cwd".into();

    for request in [bad_session, bad_cwd] {
        assert!(matches!(
            adapter.start_turn(request),
            Err(AdapterError::InvalidRequest(_))
        ));
    }

    assert!(!fake.log.join("args").exists(), "fake must not be spawned");
}
