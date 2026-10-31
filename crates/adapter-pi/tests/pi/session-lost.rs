use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::RunNotice;

use crate::fake_pi::{collect, ended, fake, fake_with, fast_timeouts};

#[tokio::test]
async fn a_resume_whose_session_pi_never_saved_starts_fresh_with_a_notice() {
    let missing = fake("turn", "text-turn.jsonl");
    let saved_file = missing.root.path().join("saved.jsonl");

    std::fs::write(&saved_file, "{\"type\":\"session\"}\n").unwrap();

    let saved = fake_with("turn", "text-turn.jsonl", Some(&saved_file));
    let request = missing.request(true, None);
    let NativeSessionId(id) = request.native_session_id.clone();

    let (_a, mut lost) = missing.start(fast_timeouts(), request);
    let (_b, mut kept) = saved.start(fast_timeouts(), saved.request(true, None));
    let lost_events = collect(&mut lost).await;
    let kept_events = collect(&mut kept).await;

    let started = |events: &[AdapterEvent]| {
        events
            .iter()
            .position(|event| matches!(event, AdapterEvent::SessionStarted { .. }))
    };

    assert_eq!(
        lost_events[0],
        AdapterEvent::Notice(RunNotice::context_lost())
    );

    assert!(matches!(
        &lost_events[1],
        AdapterEvent::SessionStarted { native_session_id, .. } if native_session_id.0 == id
    ));

    assert!(matches!(
        ended(&lost_events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));

    assert!(missing.logged("stdin").contains("\"prompt\""));

    assert_eq!(
        started(&kept_events),
        Some(0),
        "a saved session needs no notice"
    );

    assert!(matches!(
        ended(&kept_events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}
