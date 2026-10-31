use crate::fake_codex::{FAKE_THREAD, collect, ended, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::context_window::{COMPACT_COMMAND, Compaction};

#[tokio::test]
async fn compact_resumes_the_thread_and_starts_codex_compaction_instead_of_a_turn() {
    let fake = fake("turn", "compact-turn.jsonl");

    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        images: Vec::new(),
        native_session_id: markhor_contract::ids::NativeSessionId(FAKE_THREAD.into()),
        ..fake.request(true, Some("gpt-5.5"))
    };

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let sent = fake.sent();

    let methods: Vec<&str> = sent
        .iter()
        .map(|line| line["method"].as_str().unwrap())
        .collect();

    assert_eq!(
        methods,
        [
            "initialize",
            "initialized",
            "thread/resume",
            "thread/compact/start"
        ]
    );

    assert_eq!(
        sent[3]["params"],
        serde_json::json!({ "threadId": FAKE_THREAD })
    );

    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, AdapterEvent::Compacted(_)))
            .collect::<Vec<_>>(),
        [&AdapterEvent::Compacted(Compaction {
            before_tokens: None,
            after_tokens: None,
        })],
        "thread/compacted is the same compaction"
    );

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Context(_)))
    );

    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
