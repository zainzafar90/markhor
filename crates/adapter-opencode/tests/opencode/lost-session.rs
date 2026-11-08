use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::RunNotice;

use serde_json::json;

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake, fake_with, fast_timeouts, text_of};

async fn resume(fake: &FakeOpenCode, session: &str) -> Vec<AdapterEvent> {
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId(session.into());

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await
}

#[tokio::test]
async fn a_session_opencode_lost_starts_fresh_with_a_notice_first() {
    let fake = fake("text-turn");
    let events = resume(&fake, "ses_gone1").await;

    assert_eq!(events[0], AdapterEvent::Notice(RunNotice::context_lost()));
    assert!(matches!(
        &events[1],
        AdapterEvent::SessionStarted { native_session_id, .. } if native_session_id.0 == "ses_fake1"
    ));
    assert_eq!(text_of(&events), "Hello there!");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
    assert_eq!(fake.calls("POST", "/api/session").len(), 1);
    assert_eq!(fake.calls("POST", "/api/session/ses_fake1/prompt").len(), 1);
}

#[tokio::test]
async fn a_session_lookup_that_errors_otherwise_stays_a_failure() {
    let fake = fake("text-turn");
    let events = resume(&fake, "ses_broken1").await;

    assert!(
        matches!(
            events.as_slice(),
            [AdapterEvent::Ended { status: TurnEndStatus::Failed, error: Some(error) }]
                if error.contains("HTTP 500")
        ),
        "{events:?}"
    );
    assert!(fake.calls("POST", "/api/session").is_empty());
}

#[tokio::test]
async fn a_session_lost_after_lookup_starts_fresh_once_with_a_notice() {
    let fake = fake_with("text-turn", json!({ "prompt_failure": "gone" }));
    let events = resume(&fake, "ses_existing1").await;

    assert_eq!(events[1], AdapterEvent::Notice(RunNotice::context_lost()));
    assert!(matches!(
        &events[2],
        AdapterEvent::SessionStarted { native_session_id, .. } if native_session_id.0 == "ses_fake2"
    ));
    assert_eq!(text_of(&events), "Hello there!");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
    assert_eq!(fake.calls("POST", "/api/session").len(), 1);
    assert_eq!(
        fake.calls("POST", "/api/session/ses_existing1/prompt")
            .len(),
        1
    );
    assert_eq!(fake.calls("POST", "/api/session/ses_fake2/prompt").len(), 1);
}
