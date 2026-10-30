use std::path::PathBuf;
use std::time::Duration;

use markhor_adapter_opencode::{OpenCodeAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake, fake_with, fast_timeouts, group_gone, text_of};

#[tokio::test]
async fn server_dying_silently_after_the_prompt_is_unknown() {
    let fake = fake("silent-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(events.len(), 2, "{events:?}");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some("agent exited without output (opencode serve exited with status 0)".into()),
        }
    );
}

#[tokio::test]
async fn server_dying_mid_turn_fails_and_keeps_output() {
    let fake = fake("midturn-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Partial");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("agent exited mid-turn (opencode serve exited with status 0)".into()),
        }
    );
}

#[tokio::test]
async fn server_that_never_answers_times_out_and_is_killed() {
    let fake = fake_with("text-turn", json!({"start": "hang"}));
    /* slow process start under load needs headroom */
    let timeouts = Timeouts {
        start: Duration::from_secs(5),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(
        events,
        [AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("opencode serve did not report its port within 5s".into()),
        }]
    );
    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "server group survived"
    );
}

#[tokio::test]
async fn silence_after_output_fails_and_interrupts_the_session() {
    let fake = fake("stubborn-turn");
    let timeouts = Timeouts {
        silence: Duration::from_millis(1500),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 1.5s".into()),
        }
    );

    tokio::time::sleep(Duration::from_millis(300)).await;

    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}

#[tokio::test]
async fn missing_binary_is_reported() {
    let fake = fake("text-turn");

    for binary in [
        "/nonexistent/markhor/opencode",
        "markhor-no-such-opencode-binary",
    ] {
        let adapter = OpenCodeAdapter::new(Some(PathBuf::from(binary)), fast_timeouts());

        let result = adapter.start_turn(fake.request());

        assert!(
            matches!(&result, Err(AdapterError::BinaryNotFound(path)) if path == binary),
            "unexpected result for {binary}"
        );
    }
}

#[tokio::test]
async fn invalid_requests_are_rejected_before_the_server_starts() {
    let fake = fake("text-turn");
    let adapter = fake.adapter(fast_timeouts());

    let mut bad_session = fake.request();
    bad_session.resume = true;
    bad_session.native_session_id = NativeSessionId("ses_../../api/config".into());

    let mut bad_model = fake.request();
    bad_model.model = Some("no-provider".into());

    let mut bad_cwd = fake.request();
    bad_cwd.cwd = "/nonexistent/markhor/cwd".into();

    for request in [bad_session, bad_model, bad_cwd] {
        assert!(matches!(
            adapter.start_turn(request),
            Err(AdapterError::InvalidRequest(_))
        ));
    }

    assert!(!fake.log.join("args").exists(), "fake must not be spawned");
}
