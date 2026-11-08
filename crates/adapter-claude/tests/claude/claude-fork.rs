use crate::args::{expected, run};
use crate::fake_claude::{collect, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, SessionCut};
use markhor_contract::ids::{NativeSessionId, RunId};

fn cut(keep_until: Option<&str>, single: bool) -> SessionCut {
    SessionCut {
        drops_run: Some(RunId::new_v7()),
        keep_until: keep_until.map(str::to_owned),
        new_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        single,
    }
}

#[tokio::test]
async fn a_cut_forks_the_old_session_at_its_last_kept_message() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(true, None);
    let source = request.native_session_id.0.clone();
    let wanted = cut(Some("5b2c8f0e-1d3a-4e6b-9c7d-8a9b0c1d2e3f"), false);
    let fresh = wanted.new_session_id.0.clone();

    request.cut = Some(wanted);

    let args = run(&fake, request).await;

    assert_eq!(
        args,
        expected(&[
            "--resume",
            &source,
            "--fork-session",
            "--session-id",
            &fresh,
            "--resume-session-at",
            "5b2c8f0e-1d3a-4e6b-9c7d-8a9b0c1d2e3f",
            "--model",
            "default",
        ])
    );
}

#[tokio::test]
async fn one_dropped_turn_adds_the_guard_with_that_turns_run_id() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(true, None);
    let wanted = cut(Some("5b2c8f0e-1d3a-4e6b-9c7d-8a9b0c1d2e3f"), true);
    let dropped = wanted.drops_run.map(|run| run.to_string()).unwrap();

    request.cut = Some(wanted);

    let args = run(&fake, request).await;
    let guard = args
        .iter()
        .position(|arg| arg == "--resume-drops-turn")
        .unwrap();

    assert_eq!(args[guard + 1], dropped);
}

#[tokio::test]
async fn a_forked_turn_reports_the_session_id_it_was_given() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(true, None);
    let wanted = cut(None, false);
    let fresh = wanted.new_session_id.clone();

    request.cut = Some(wanted);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let started = events.iter().find_map(|event| match event {
        AdapterEvent::SessionStarted {
            native_session_id, ..
        } => Some(native_session_id.clone()),
        _ => None,
    });

    assert_eq!(started, Some(fresh));
}

#[tokio::test]
async fn a_tail_pin_forks_at_the_kept_message_with_no_drop_guard() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(true, None);
    let source = request.native_session_id.0.clone();
    let mut pinned = cut(Some("5b2c8f0e-1d3a-4e6b-9c7d-8a9b0c1d2e3f"), false);
    let fresh = pinned.new_session_id.0.clone();

    pinned.drops_run = None;
    request.cut = Some(pinned);

    let args = run(&fake, request).await;

    assert_eq!(
        args,
        expected(&[
            "--resume",
            &source,
            "--fork-session",
            "--session-id",
            &fresh,
            "--resume-session-at",
            "5b2c8f0e-1d3a-4e6b-9c7d-8a9b0c1d2e3f",
            "--model",
            "default",
        ])
    );
}

#[tokio::test]
async fn a_cut_on_a_first_turn_is_ignored_because_there_is_nothing_to_fork() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(false, None);
    let session = request.native_session_id.0.clone();

    request.cut = Some(cut(Some("x"), true));

    let args = run(&fake, request).await;

    assert_eq!(args, expected(&["--session-id", &session]));
}
