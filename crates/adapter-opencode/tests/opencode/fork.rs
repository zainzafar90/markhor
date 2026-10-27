use zenro_contract::adapter::{
    Adapter, AdapterEvent, CutError, SessionCut, TailQuery, TurnEndStatus,
};
use zenro_contract::ids::{NativeSessionId, RunId};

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
    let fake = fake("text-turn");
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

async fn tail_fork(fake: &FakeOpenCode, source: &str, tail: Option<&str>) -> Vec<AdapterEvent> {
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId(source.into());
    request.cut = Some(SessionCut {
        drops_run: None,
        keep_until: tail.map(str::to_owned),
        new_session_id: NativeSessionId("ignored".into()),
        single: false,
    });

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await
}

fn tail_query(fake: &FakeOpenCode, session: &str) -> TailQuery {
    TailQuery {
        cwd: fake.cwd.display().to_string(),
        native_session_id: NativeSessionId(session.into()),
        run_id: RunId::new_v7(),
        kept_ref: None,
        config_dir: None,
    }
}

#[tokio::test]
async fn a_tail_pin_forks_before_the_first_message_after_it() {
    let fake = fake("fork-tail");
    let events = tail_fork(&fake, "ses_existing1", Some("msg_t3")).await;
    let forks = fake.calls("POST", "/api/session/ses_existing1/fork");

    assert_eq!(forks.len(), 1);
    assert_eq!(forks[0]["body"]["before"], "msg_t4");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_tail_pin_on_the_newest_message_forks_the_whole_session() {
    let fake = fake("fork-tail");

    tail_fork(&fake, "ses_existing1", Some("msg_t5")).await;

    let forks = fake.calls("POST", "/api/session/ses_existing1/fork");

    assert_eq!(forks.len(), 1);
    assert!(forks[0]["body"].get("before").is_none());
}

#[tokio::test]
async fn a_fork_with_no_boundary_fails_instead_of_copying_the_whole_session() {
    let fake = fake("fork-tail");
    let events = tail_fork(&fake, "ses_existing1", None).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert!(
        fake.calls("POST", "/api/session/ses_existing1/fork")
            .is_empty()
    );
    assert!(fake.calls("POST", "/api/session").is_empty());
}

#[tokio::test]
async fn the_tail_of_a_session_is_its_newest_message() {
    let fake = fake("fork-tail");
    let adapter = fake.adapter(fast_timeouts());
    let query = tail_query(&fake, "ses_existing1");
    let tail = tokio::task::spawn_blocking(move || adapter.resolve_tail(query))
        .await
        .unwrap();

    assert_eq!(tail, Ok("msg_t5".to_owned()));
}

#[tokio::test]
async fn a_session_opencode_lost_has_no_tail_to_pin() {
    let fake = fake("fork-tail");
    let adapter = fake.adapter(fast_timeouts());
    let query = tail_query(&fake, "ses_gone1");
    let tail = tokio::task::spawn_blocking(move || adapter.resolve_tail(query))
        .await
        .unwrap();

    assert!(matches!(tail, Err(CutError::NotFound(_))), "{tail:?}");
}
