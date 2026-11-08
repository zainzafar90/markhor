use markhor_contract::adapter::{AdapterEvent, SessionCut, TurnEndStatus};
use markhor_contract::ids::{NativeSessionId, RunId};

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake, fast_timeouts};

async fn fork_from(fake: &FakeOpenCode, source: &str, before: Option<&str>) -> Vec<AdapterEvent> {
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId(source.into());
    request.cut = Some(SessionCut {
        drops_run: Some(RunId::new_v7()),
        keep_until: before.map(str::to_owned),
        new_session_id: NativeSessionId("ignored".into()),
        single: false,
    });

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await
}

#[tokio::test]
async fn a_cut_forks_the_session_before_the_dropped_message_and_prompts_the_fork() {
    let fake = fake("fork-source-turn");
    let events = fork_from(&fake, "ses_existing1", Some("msg_dropped")).await;
    let forks = fake.calls("POST", "/api/session/ses_existing1/fork");

    assert_eq!(forks.len(), 1);
    assert_eq!(forks[0]["body"]["before"], "msg_dropped");
    assert!(matches!(
        events.iter().find(|event| matches!(event, AdapterEvent::SessionStarted { .. })),
        Some(AdapterEvent::SessionStarted { native_session_id, .. }) if native_session_id.0.starts_with("ses_fork")
    ));
    assert_eq!(
        fake.calls("POST", "/api/session").len(),
        0,
        "a fork never creates a fresh session"
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_source_session_opencode_lost_fails_the_turn_instead_of_starting_fresh() {
    let fake = fake("text-turn");
    let events = fork_from(&fake, "ses_gone1", Some("msg_dropped")).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert!(fake.calls("POST", "/api/session").is_empty());
    assert!(fake.calls("POST", "/api/session/ses_gone1/fork").is_empty());
}

#[tokio::test]
async fn a_dropped_turn_whose_prompt_never_reached_opencode_fails_the_fork() {
    let fake = fake("text-turn");
    let events = fork_from(&fake, "ses_existing1", Some("msg_never_sent")).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(error),
            ..
        } if error.contains("never reached OpenCode")
    ));
    assert!(
        fake.calls("POST", "/api/session/ses_existing1/fork")
            .is_empty()
    );
}
