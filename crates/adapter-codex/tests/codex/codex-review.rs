use crate::fake_codex::{FAKE_THREAD, collect, ended, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};

#[tokio::test]
async fn review_starts_a_codex_review_and_shows_its_findings() {
    let fake = fake("turn", "review-turn.jsonl");
    let request = TurnRequest {
        text: "/review".to_owned(),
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
        ["initialize", "initialized", "thread/resume", "review/start"]
    );
    assert_eq!(
        sent[3]["params"],
        serde_json::json!({
            "threadId": FAKE_THREAD,
            "target": { "type": "uncommittedChanges" },
            "delivery": "inline",
        })
    );
    assert!(events.contains(&AdapterEvent::TextDelta(
        "One finding: unchecked index.".into()
    )));
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
