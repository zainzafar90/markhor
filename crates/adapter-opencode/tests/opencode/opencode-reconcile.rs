use std::time::Duration;

use markhor_contract::adapter::Adapter;
use markhor_contract::context_window::COMPACT_COMMAND;
use markhor_contract::ids::{NativeSessionId, RunId};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::fake_opencode::{FakeOpenCode, collect, fake, fast_timeouts};

const DISPATCHED: &str = "2026-10-24T12:00:00.000Z";

pub fn ask(fake: &FakeOpenCode, session: &str, resume: bool) -> ReconcileRequest {
    ReconcileRequest {
        started: false,
        steers: Vec::new(),
        run_id: RunId::new_v7(),
        native_session_id: NativeSessionId(session.to_owned()),
        cwd: fake.cwd.display().to_string(),
        prompt: "Say hello".to_owned(),
        dispatched_at: DISPATCHED.to_owned(),
        resume,
        shown_text: String::new(),
        config_dir: None,
        transcript_boundary: None,
    }
}

async fn verdict_of(fake: &FakeOpenCode, session: &str, resume: bool) -> Reconciled {
    let adapter = fake.adapter(fast_timeouts());
    let receiver = adapter.reconcile(ask(fake, session, resume)).unwrap();
    let verdict = tokio::time::timeout(Duration::from_secs(20), receiver)
        .await
        .expect("reconcile timed out")
        .unwrap();

    assert_only_reads(fake);

    verdict
}

async fn reconcile(scenario: &str) -> Reconciled {
    verdict_of(&fake(scenario), "ses_existing1", true).await
}

fn assert_only_reads(fake: &FakeOpenCode) {
    let requests = fake.requests();

    assert!(!requests.is_empty());

    for request in requests {
        assert_eq!(request["method"], "GET", "not read-only: {request}");
    }
}

fn unknown(reason: &str) -> Reconciled {
    Reconciled::Unknown {
        reason: reason.to_owned(),
    }
}

#[tokio::test]
async fn a_prompt_missing_from_the_window_is_not_started() {
    assert_eq!(
        reconcile("history-not-started").await,
        Reconciled::NotStarted {
            evidence: "OpenCode never received the prompt".to_owned()
        }
    );
}

#[tokio::test]
async fn a_finished_turn_is_completed_with_its_text() {
    assert_eq!(
        reconcile("history-completed").await,
        Reconciled::Completed {
            evidence: "OpenCode finished the turn".to_owned(),
            text: Some("Hello world".to_owned()),
        }
    );
}

#[tokio::test]
async fn an_interrupted_turn_is_interrupted() {
    assert_eq!(
        reconcile("history-interrupted").await,
        Reconciled::Interrupted {
            evidence: "OpenCode reports the turn was interrupted".to_owned(),
            text: None,
        }
    );
}

#[tokio::test]
async fn a_finished_compact_is_completed_from_its_compaction_message_not_a_prompt() {
    let fake = fake("history-compacted");
    let adapter = fake.adapter(fast_timeouts());
    let request = ReconcileRequest {
        started: false,
        steers: Vec::new(),
        prompt: COMPACT_COMMAND.to_owned(),
        ..ask(&fake, "ses_existing1", true)
    };
    let verdict = adapter.reconcile(request).unwrap().await.unwrap();

    assert_eq!(
        verdict,
        Reconciled::Completed {
            evidence: "OpenCode finished the turn".to_owned(),
            text: None,
        }
    );
}

#[tokio::test]
async fn a_turn_still_running_is_unknown() {
    assert_eq!(
        reconcile("history-running").await,
        unknown("OpenCode was still working on the turn")
    );
}

#[tokio::test]
async fn a_duplicated_prompt_is_unknown() {
    assert_eq!(
        reconcile("history-duplicate").await,
        unknown("the prompt appears 2 times in OpenCode since dispatch")
    );
}

#[tokio::test]
async fn a_missing_session_is_not_started_only_on_a_first_turn() {
    let fake = fake("history-completed");

    assert_eq!(
        verdict_of(&fake, "ses_missing1", false).await,
        Reconciled::NotStarted {
            evidence: "OpenCode has no such session".to_owned()
        }
    );
    assert_eq!(
        verdict_of(&fake, "ses_missing1", true).await,
        unknown("OpenCode no longer has this session")
    );
}

#[tokio::test]
async fn long_histories_are_paged_up_to_five_pages() {
    let long = fake("history-long");

    assert_eq!(
        verdict_of(&long, "ses_existing1", true).await,
        Reconciled::Completed {
            evidence: "OpenCode finished the turn".to_owned(),
            text: Some("Done".to_owned()),
        }
    );
    assert_eq!(
        long.calls(
            "GET",
            "/api/session/ses_existing1/message?cursor=o%3D200%26x&limit=200"
        )
        .len(),
        1
    );

    let endless = fake("history-endless");

    assert_eq!(
        verdict_of(&endless, "ses_existing1", true).await,
        unknown("OpenCode history since dispatch is longer than 5 pages")
    );
}

#[tokio::test]
async fn reconcile_reuses_the_running_server() {
    let fake = fake("text-turn");
    let adapter = fake.adapter(fast_timeouts());
    let mut turn = adapter.start_turn(fake.request()).unwrap();

    collect(&mut turn).await;

    let verdict = adapter.reconcile(ask(&fake, "ses_fake1", true)).unwrap();

    assert_eq!(
        verdict.await.unwrap(),
        Reconciled::NotStarted {
            evidence: "OpenCode never received the prompt".to_owned()
        }
    );
    assert_eq!(fake.calls("GET", "/api/info").len(), 1, "one shared server");
}
