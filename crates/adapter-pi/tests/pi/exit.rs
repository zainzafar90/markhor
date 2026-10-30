use std::path::PathBuf;
use std::time::Duration;

use markhor_adapter_pi::{PiAdapter, PiDirs, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus};
use markhor_contract::agent_controls::{PermissionMode, PlanMode};

use crate::fake_pi::{collect, ended, fake, fast_timeouts, group_gone, process_gone};

#[tokio::test]
async fn silent_exit_after_the_prompt_is_unknown() {
    let fake = fake("silent", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(fake.sent().last().unwrap()["type"], "prompt");
    assert_eq!(
        events,
        [AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some("agent exited without output; pi exited with status 0".into()),
        }]
    );
}

#[tokio::test]
async fn exit_mid_turn_fails_and_keeps_output() {
    let fake = fake("crash", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(matches!(events[0], AdapterEvent::SessionStarted { .. }));
    assert_eq!(events[1], AdapterEvent::TextDelta("Partial".into()));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("agent exited mid-turn; pi exited with status 0".into()),
        }
    );
}

#[tokio::test]
async fn exit_after_settling_keeps_the_recorded_result_and_usage() {
    let fake = fake("crash", "settled-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(
        events.iter().any(|event| matches!(
            event,
            AdapterEvent::Usage(usage) if usage.run.is_some() && usage.session.is_none()
        )),
        "{events:?}"
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn missing_handshake_times_out_and_kills_the_group() {
    let fake = fake("hang", "text-turn.jsonl");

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
async fn silence_after_output_fails_the_turn() {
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
async fn missing_binary_and_bad_requests_are_rejected_before_spawn() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(false, None);

    for binary in ["/nonexistent/markhor/pi", "markhor-no-such-pi-binary"] {
        let adapter = PiAdapter::new(
            Some(PathBuf::from(binary)),
            fast_timeouts(),
            PiDirs::default(),
        );
        let result = adapter.start_turn(request.clone());

        assert!(matches!(&result, Err(AdapterError::BinaryNotFound(path)) if path == binary));
    }

    let mut bad_id = fake.request(false, None);
    bad_id.native_session_id.0 = "--session".into();

    let mut bad_model = fake.request(false, None);
    bad_model.model = Some("--help".into());

    let mut asks_first = fake.request(false, None);
    asks_first.controls.permission_mode = PermissionMode::Ask;

    let mut plans = fake.request(false, None);
    plans.controls.plan = PlanMode::On;

    for request in [bad_id, bad_model, asks_first, plans] {
        assert!(matches!(
            fake.adapter(fast_timeouts()).start_turn(request),
            Err(AdapterError::InvalidRequest(_))
        ));
    }

    assert!(!fake.log.join("args").exists(), "fake must not be spawned");
}

#[test]
fn a_turn_cancelled_before_its_first_poll_still_kills_the_group() {
    let fake = fake("hang", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let handle = runtime.block_on(async { adapter.start_turn(fake.request(false, None)) });

    while !fake.log.join("grandchild").exists() {
        std::thread::sleep(Duration::from_millis(20));
    }

    drop(runtime);
    drop(handle);

    let grandchild = fake.logged_pid("grandchild");
    let checker = tokio::runtime::Runtime::new().unwrap();

    assert!(
        checker.block_on(process_gone(grandchild)),
        "the unpolled turn left pi's group running"
    );
}
