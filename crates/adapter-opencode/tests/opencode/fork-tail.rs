use markhor_adapter_opencode::prompt_message_id;
use markhor_contract::adapter::{
    Adapter, AdapterEvent, CutError, CutQuery, SessionCut, TailQuery, TurnEndStatus,
};
use markhor_contract::ids::{NativeSessionId, RunId};
use serde_json::json;

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake_with, fast_timeouts};

/* history: first prompt, answer, idle, second prompt, answer */
fn world() -> (FakeOpenCode, RunId, RunId) {
    let (first, second) = (RunId::new_v7(), RunId::new_v7());
    let ids = json!({ "p1": prompt_message_id(first), "p2": prompt_message_id(second) });

    (
        fake_with("fork-tail", json!({ "fill": ids })),
        first,
        second,
    )
}

async fn tail_fork(fake: &FakeOpenCode, tail: Option<&str>) -> Vec<AdapterEvent> {
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId("ses_existing1".into());
    request.cut = Some(SessionCut {
        drops_run: None,
        keep_until: tail.map(str::to_owned),
        new_session_id: NativeSessionId("ignored".into()),
        single: false,
    });

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await
}

fn tail_query(fake: &FakeOpenCode, session: &str, run: RunId, later: Vec<RunId>) -> TailQuery {
    TailQuery {
        cwd: fake.cwd.display().to_string(),
        native_session_id: NativeSessionId(session.into()),
        run_id: run,
        later_runs: later,
        kept_ref: None,
        later_refs: Vec::new(),
        config_dir: None,
    }
}

async fn tail_of(fake: &FakeOpenCode, query: TailQuery) -> Result<String, CutError> {
    let adapter = fake.adapter(fast_timeouts());

    tokio::task::spawn_blocking(move || adapter.resolve_tail(query))
        .await
        .unwrap()
}

#[tokio::test]
async fn a_tail_pin_forks_before_the_message_that_follows_it_in_history() {
    let (fake, _, second) = world();
    let events = tail_fork(&fake, Some("msg_t3")).await;
    let forks = fake.calls("POST", "/api/session/ses_existing1/fork");

    assert_eq!(forks.len(), 1);
    assert_eq!(
        forks[0]["body"]["before"],
        prompt_message_id(second).as_str()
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
async fn a_tail_pin_on_the_newest_message_forks_the_whole_session_after_checking_it_did_not_grow() {
    let (fake, _, _) = world();

    tail_fork(&fake, Some("msg_t5")).await;

    let forks = fake.calls("POST", "/api/session/ses_existing1/fork");
    let reads = fake.calls(
        "GET",
        "/api/session/ses_existing1/message?order=desc&limit=200",
    );

    assert_eq!(forks.len(), 1);
    assert!(forks[0]["body"].get("before").is_none());
    assert_eq!(reads.len(), 2, "one read before the fork, one after");
}

#[tokio::test]
async fn a_pin_that_is_not_in_history_fails_the_turn_instead_of_forking() {
    let (fake, _, _) = world();
    let events = tail_fork(&fake, Some("msg_gone")).await;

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
}

#[tokio::test]
async fn a_fork_with_no_boundary_fails_instead_of_copying_the_whole_session() {
    let (fake, _, _) = world();
    let events = tail_fork(&fake, None).await;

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
async fn the_tail_of_a_turn_is_the_message_before_the_next_runs_prompt() {
    let (fake, first, second) = world();
    let query = tail_query(&fake, "ses_existing1", first, vec![second]);

    assert_eq!(tail_of(&fake, query).await, Ok("msg_t3".to_owned()));
}

#[tokio::test]
async fn the_tail_of_the_last_turn_is_the_newest_message() {
    let (fake, _, second) = world();
    let query = tail_query(&fake, "ses_existing1", second, Vec::new());

    assert_eq!(tail_of(&fake, query).await, Ok("msg_t5".to_owned()));
}

#[tokio::test]
async fn a_run_opencode_never_received_has_no_tail_to_pin() {
    let (fake, _, _) = world();
    let query = tail_query(&fake, "ses_existing1", RunId::new_v7(), Vec::new());

    assert!(matches!(
        tail_of(&fake, query).await,
        Err(CutError::NotFound(_))
    ));
}

#[tokio::test]
async fn a_session_opencode_lost_has_no_tail_to_pin() {
    let (fake, first, _) = world();
    let query = tail_query(&fake, "ses_gone1", first, Vec::new());

    assert!(matches!(
        tail_of(&fake, query).await,
        Err(CutError::NotFound(_))
    ));
}

#[tokio::test]
async fn stored_refs_stand_in_for_ids_opencode_chose_itself() {
    let (fake, first, second) = world();
    let mut query = tail_query(&fake, "ses_existing1", RunId::new_v7(), Vec::new());

    query.kept_ref = Some(prompt_message_id(first));
    query.later_refs = vec![prompt_message_id(second)];

    assert_eq!(tail_of(&fake, query).await, Ok("msg_t3".to_owned()));
}

#[test]
fn a_cut_before_a_command_turn_uses_its_stored_message_id() {
    let (fake, _, _) = world();
    let cut = |dropped_ref: Option<&str>| CutQuery {
        cwd: fake.cwd.display().to_string(),
        native_session_id: NativeSessionId("ses_existing1".into()),
        drops_run: RunId::new_v7(),
        kept_ref: None,
        dropped_ref: dropped_ref.map(str::to_owned),
        kept_run: None,
        later_runs: Vec::new(),
        later_refs: Vec::new(),
        config_dir: None,
    };
    let adapter = fake.adapter(fast_timeouts());

    assert_eq!(
        adapter.resolve_cut(cut(Some("msg_command"))),
        Ok(Some("msg_command".to_owned()))
    );
}
