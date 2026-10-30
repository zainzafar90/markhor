use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::RunNotice;

use crate::fake_codex::{FakeCodex, collect, ended, fake, fast_timeouts};

const FRESH: &str = "019a0000-0000-7000-8000-00000000f4e5";

fn methods(fake: &FakeCodex) -> Vec<String> {
    fake.sent()
        .iter()
        .filter_map(|line| line["method"].as_str().map(str::to_owned))
        .collect()
}

async fn resume_failing_with(error: &str) -> (FakeCodex, Vec<AdapterEvent>) {
    let fake = fake("turn", "text-turn.jsonl");

    fake.set_env("FAKE_CODEX_RESUME_ERROR", error);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(true, Some("gpt-5.5")));
    let events = collect(&mut handle).await;

    (fake, events)
}

#[tokio::test]
async fn turn_start_carries_the_run_id_as_its_client_message_id() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(false, None);
    let run_id = request.run_id.to_string();
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let sent = fake.sent();
    let turn = sent
        .iter()
        .find(|line| line["method"] == "turn/start")
        .unwrap();

    assert_eq!(turn["params"]["clientUserMessageId"], run_id.as_str());
}

#[tokio::test]
async fn an_archived_thread_is_unarchived_and_resumed_once() {
    let (fake, events) = resume_failing_with("session 019a is archived").await;

    assert_eq!(
        methods(&fake),
        [
            "initialize",
            "initialized",
            "thread/resume",
            "thread/unarchive",
            "thread/resume",
            "turn/start"
        ]
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Notice(_)))
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn a_missing_rollout_starts_one_fresh_thread_with_a_context_lost_notice() {
    let (fake, events) = resume_failing_with("no rollout found for thread id 019a").await;

    assert_eq!(
        methods(&fake),
        [
            "initialize",
            "initialized",
            "thread/resume",
            "thread/start",
            "turn/start"
        ]
    );
    assert_eq!(events[0], AdapterEvent::Notice(RunNotice::context_lost()));
    assert!(matches!(
        &events[1],
        AdapterEvent::SessionStarted { native_session_id, .. }
            if *native_session_id == NativeSessionId(FRESH.to_owned())
    ));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn any_other_resume_failure_still_fails_the_turn() {
    let (fake, events) = resume_failing_with("permission denied reading config").await;

    assert_eq!(
        methods(&fake),
        ["initialize", "initialized", "thread/resume"]
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("codex thread/resume failed: permission denied reading config".into()),
        }
    );
}
