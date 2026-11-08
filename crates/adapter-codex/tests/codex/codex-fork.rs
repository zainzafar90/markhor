use markhor_contract::adapter::{AdapterEvent, SessionCut, TurnEndStatus};
use markhor_contract::ids::{NativeSessionId, RunId};

use crate::fake_codex::{FakeCodex, collect, ended, fake, fast_timeouts};

fn forking(fake: &FakeCodex, keep_until: Option<&str>) -> markhor_contract::adapter::TurnRequest {
    let mut request = fake.request(true, Some("gpt-5.5"));

    request.cut = Some(SessionCut {
        drops_run: Some(RunId::new_v7()),
        keep_until: keep_until.map(str::to_owned),
        new_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        single: false,
    });

    request
}

fn methods(fake: &FakeCodex) -> Vec<String> {
    fake.sent()
        .iter()
        .filter_map(|line| line["method"].as_str().map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn a_cut_forks_the_thread_through_its_last_kept_turn_and_never_resumes_it() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = forking(&fake, Some("turn-0"));
    let source = request.native_session_id.0.clone();
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let sent = fake.sent();
    let fork = sent
        .iter()
        .find(|line| line["method"] == "thread/fork")
        .unwrap();

    assert_eq!(fork["params"]["threadId"], source.as_str());
    assert_eq!(fork["params"]["lastTurnId"], "turn-0");
    assert!(!methods(&fake).contains(&"thread/resume".to_owned()));
}

#[tokio::test]
async fn the_forked_thread_is_reported_as_the_new_session_and_the_turn_id_is_kept() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = forking(&fake, Some("turn-0"));
    let source = request.native_session_id.clone();
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let started = events.iter().find_map(|event| match event {
        AdapterEvent::SessionStarted {
            native_session_id, ..
        } => Some(native_session_id.clone()),
        _ => None,
    });

    assert!(started.is_some_and(|id| id != source));
    assert!(events.contains(&AdapterEvent::NativeTurn {
        turn_ref: "turn-1".to_owned()
    }));
}

#[tokio::test]
async fn a_tail_pin_forks_through_the_pinned_turn_with_nothing_dropped() {
    let fake = fake("turn", "text-turn.jsonl");
    let mut request = forking(&fake, Some("turn-0"));

    if let Some(cut) = request.cut.as_mut() {
        cut.drops_run = None;
    }

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let sent = fake.sent();
    let fork = sent
        .iter()
        .find(|line| line["method"] == "thread/fork")
        .unwrap();

    assert_eq!(fork["params"]["lastTurnId"], "turn-0");
}

#[tokio::test]
async fn a_whole_thread_fork_names_no_last_turn() {
    let fake = fake("turn", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), forking(&fake, None));

    collect(&mut handle).await;

    let sent = fake.sent();
    let fork = sent
        .iter()
        .find(|line| line["method"] == "thread/fork")
        .unwrap();

    assert!(fork["params"].get("lastTurnId").is_none());
}

#[tokio::test]
async fn a_fork_the_agent_refuses_fails_the_turn_instead_of_starting_fresh() {
    let fake = fake("turn", "text-turn.jsonl");

    fake.set_env("FAKE_CODEX_FORK_ERROR", "thread not found: x");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), forking(&fake, Some("turn-0")));
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert!(!methods(&fake).contains(&"thread/start".to_owned()));
    assert!(!methods(&fake).contains(&"turn/start".to_owned()));
}
