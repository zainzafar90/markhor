use std::io::Write;

use markhor_contract::adapter::Adapter;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::reconcile::{BoundaryAsk, Reconciled};
use serde_json::json;

use crate::fake_pi::{fake, fast_timeouts};
use crate::reconcile::{request, session_file, write_history};

fn ask(cwd: &str) -> BoundaryAsk {
    BoundaryAsk {
        native_session_id: NativeSessionId("0190f0a0-0000-7000-8000-0000000000aa".into()),
        cwd: cwd.into(),
        config_dir: None,
    }
}

#[test]
fn the_boundary_is_the_session_file_length_or_zero_before_it_exists() {
    let fake = fake("turn", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let ask = ask(&fake.cwd.display().to_string());

    assert_eq!(adapter.transcript_boundary(&ask), Some(0));

    write_history(&fake, "Say hello", "stop");

    let length = std::fs::metadata(session_file(&fake)).unwrap().len();

    assert_eq!(adapter.transcript_boundary(&ask), Some(length));
}

#[tokio::test]
async fn a_clock_rollback_does_not_match_an_earlier_turns_answer() {
    let fake = fake("turn", "text-turn.jsonl");

    write_history(&fake, "Say hello", "stop");

    let mut asked = request(&fake, "Say hello", true);
    let length = std::fs::metadata(session_file(&fake)).unwrap().len();

    asked.transcript_boundary = Some(length);

    let adapter = fake.adapter(fast_timeouts());

    assert!(matches!(
        adapter.reconcile(asked.clone()).unwrap().await.unwrap(),
        Reconciled::NotStarted { .. }
    ));

    /* the same prompt saved after the mark, with an earlier time */
    let line = json!({ "type": "message", "message": {
        "role": "user", "content": "Say hello", "timestamp": 1,
    }});
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(session_file(&fake))
        .unwrap();

    writeln!(file, "{line}").unwrap();

    assert!(matches!(
        adapter.reconcile(asked).unwrap().await.unwrap(),
        Reconciled::Interrupted { .. }
    ));
}

#[tokio::test]
async fn a_history_shorter_than_the_boundary_is_unknown() {
    let fake = fake("turn", "text-turn.jsonl");

    write_history(&fake, "Say hello", "stop");

    let mut asked = request(&fake, "Say hello", true);

    asked.transcript_boundary = Some(1_000_000);

    let verdict = fake
        .adapter(fast_timeouts())
        .reconcile(asked)
        .unwrap()
        .await
        .unwrap();

    assert!(matches!(verdict, Reconciled::Unknown { .. }));
}
