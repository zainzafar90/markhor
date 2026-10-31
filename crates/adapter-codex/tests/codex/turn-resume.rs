use crate::fake_codex::{collect, fake, fast_timeouts};
use markhor_contract::adapter::AdapterEvent;

#[tokio::test]
async fn resume_sends_thread_resume_with_the_given_id() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(true, Some("gpt-5.5"));
    let session = request.native_session_id.clone();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    let sent = fake.sent();

    assert_eq!(sent[2]["method"], "thread/resume");
    assert_eq!(sent[2]["params"]["threadId"], session.0.as_str());
    assert_eq!(sent[3]["params"]["threadId"], session.0.as_str());

    assert!(matches!(
        &events[0],
        AdapterEvent::SessionStarted { native_session_id, .. } if *native_session_id == session
    ));
}

#[tokio::test]
async fn a_cold_resume_skips_the_thread_history_markhor_never_reads() {
    let fake = fake("turn", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(true, Some("gpt-5.5")));

    collect(&mut handle).await;

    assert_eq!(fake.sent()[2]["params"]["excludeTurns"], true);
}

#[tokio::test]
async fn every_turn_asks_for_reasoning_summaries_so_thinking_streams() {
    let fake = fake("turn", "text-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    collect(&mut handle).await;

    assert_eq!(fake.sent()[3]["params"]["summary"], "auto");
}
