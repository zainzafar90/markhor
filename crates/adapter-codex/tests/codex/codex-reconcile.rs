use std::time::Duration;

use markhor_adapter_codex::Timeouts;
use markhor_contract::adapter::Adapter;
use markhor_contract::ids::{NativeSessionId, RunId};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use serde_json::{Value, json};

use crate::fake_codex::{FAKE_THREAD, FakeCodex, fake_history, fast_timeouts, group_gone};

const PROMPT: &str = "Say hello";
const DISPATCHED: &str = "2026-10-24T12:00:00.000Z";
const AT: i64 = 1_792_843_200;

fn turn(id: &str, prompt: &str, started: Option<i64>, status: &str, said: &[&str]) -> Value {
    let mut items = vec![json!({
        "type": "userMessage", "id": format!("{id}-u"),
        "content": [{ "type": "text", "text": prompt, "text_elements": [] }],
    })];

    for text in said {
        items.push(json!({ "type": "agentMessage", "id": format!("{id}-a"), "text": text }));
    }

    json!({ "id": id, "status": status, "startedAt": started, "items": items, "error": null })
}

pub fn history(turns: Vec<Value>) -> Value {
    json!({ "id": "{{id}}", "result": { "thread": { "id": FAKE_THREAD, "turns": turns } } })
}

pub fn request(fake: &FakeCodex, thread: &str, resume: bool) -> ReconcileRequest {
    ReconcileRequest {
        started: false,
        steers: Vec::new(),
        run_id: RunId::new_v7(),
        native_session_id: NativeSessionId(thread.to_owned()),
        cwd: fake.cwd.display().to_string(),
        prompt: PROMPT.to_owned(),
        dispatched_at: DISPATCHED.to_owned(),
        resume,
        shown_text: String::new(),
        config_dir: None,
        transcript_boundary: None,
    }
}

pub async fn reconcile_with(fake: &FakeCodex, timeouts: Timeouts, resume: bool) -> Reconciled {
    let adapter = fake.adapter(timeouts);
    let answer = adapter
        .reconcile(request(fake, FAKE_THREAD, resume))
        .unwrap();

    tokio::time::timeout(Duration::from_secs(15), answer)
        .await
        .expect("reconcile timed out")
        .unwrap()
}

/* proves nothing but a read was sent */
pub async fn reconcile(fake: &FakeCodex, resume: bool) -> Reconciled {
    let answer = reconcile_with(fake, fast_timeouts(), resume).await;
    let sent = fake.sent();
    let methods: Vec<&str> = sent
        .iter()
        .filter_map(|line| line["method"].as_str())
        .collect();

    assert_eq!(methods, ["initialize", "initialized", "thread/read"]);
    assert_eq!(
        sent[2]["params"],
        json!({ "threadId": FAKE_THREAD, "includeTurns": true })
    );
    assert!(group_gone(fake.logged_pid("pid")).await);

    answer
}

#[tokio::test]
async fn a_prompt_missing_since_dispatch_was_not_started() {
    let fake = fake_history(&history(vec![
        turn("old", PROMPT, Some(AT - 60), "completed", &["Hi"]),
        turn(
            "other",
            "Something else",
            Some(AT + 1),
            "completed",
            &["Ok"],
        ),
    ]));

    assert!(matches!(
        reconcile(&fake, true).await,
        Reconciled::NotStarted { .. }
    ));
}

#[tokio::test]
async fn a_completed_turn_returns_all_unshown_agent_messages() {
    let fake = fake_history(&history(vec![
        turn("old", PROMPT, Some(AT - 60), "interrupted", &[]),
        turn(
            "ours",
            PROMPT,
            Some(AT - 3),
            "completed",
            &["Looking.", "Hello there!"],
        ),
    ]));

    assert_eq!(
        reconcile(&fake, true).await,
        Reconciled::Completed {
            evidence: "codex turn ours completed".into(),
            text: Some("Looking.Hello there!".into()),
        }
    );
}

#[tokio::test]
async fn interrupted_and_failed_turns_were_interrupted() {
    for status in ["interrupted", "failed"] {
        let mut ours = turn("ours", PROMPT, Some(AT + 1), status, &["Half"]);
        ours["error"] = json!({ "message": "usage limit" });

        let answer = reconcile(&fake_history(&history(vec![ours])), true).await;

        assert_eq!(
            answer,
            Reconciled::Interrupted {
                evidence: format!("codex turn ours {status}: usage limit"),
                text: None,
            }
        );
    }
}

#[tokio::test]
async fn running_or_repeated_prompts_are_unknown() {
    let running = history(vec![turn("ours", PROMPT, Some(AT), "inProgress", &[])]);
    let twice = history(vec![
        turn("a", PROMPT, Some(AT), "completed", &["Hi"]),
        turn("b", PROMPT, Some(AT + 2), "completed", &["Hi"]),
    ]);

    let cases = [
        (running, r#"codex turn ours is "inProgress""#),
        (twice, "prompt appears more than once since dispatch"),
    ];

    for (reply, reason) in cases {
        let answer = reconcile(&fake_history(&reply), true).await;

        assert_eq!(
            answer,
            Reconciled::Unknown {
                reason: reason.into()
            }
        );
    }
}

#[tokio::test]
async fn untimed_legacy_history_cannot_prove_which_run_completed() {
    let fake = fake_history(&history(vec![
        turn("a", PROMPT, None, "interrupted", &[]),
        turn("b", PROMPT, None, "completed", &["Done"]),
    ]));

    assert!(matches!(
        reconcile(&fake, true).await,
        Reconciled::Unknown { .. }
    ));
}
