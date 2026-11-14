use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterNote};
use tokio::sync::mpsc;

use crate::fake_claude::{fake, fast_timeouts, fixtures};
use crate::warm::{run, warm_request};

#[tokio::test]
async fn a_parked_agents_own_reply_is_sent_as_a_note_for_the_chat() {
    let fake = fake("warm-wake", "text-turn.jsonl");
    let wake = fixtures().join("frames").join("wake-reply.jsonl");

    fake.env("FAKE_CLAUDE_WAKE", &wake.display().to_string());

    let adapter = fake.adapter(fast_timeouts());
    let (notes, mut received) = mpsc::channel(8);
    let request = warm_request(&fake);
    let chat = request.conversation_id;

    adapter.attach_notes(notes);
    run(&adapter, request).await;

    let mut notes = Vec::new();

    for _ in 0..6 {
        notes.push(
            tokio::time::timeout(Duration::from_secs(5), received.recv())
                .await
                .expect("no parked note arrived"),
        );
    }

    assert_eq!(
        notes,
        [
            Some(AdapterNote::BackgroundTasks {
                conversation_id: chat,
                tasks: Vec::new(),
            }),
            Some(AdapterNote::Awake {
                conversation_id: chat,
                awake: false,
            }),
            Some(AdapterNote::Awake {
                conversation_id: chat,
                awake: true,
            }),
            Some(AdapterNote::ParkedToolCall {
                conversation_id: chat,
                text: "Used Read: output".to_owned(),
            }),
            Some(AdapterNote::ParkedReply {
                conversation_id: chat,
                text: "The task is done.".to_owned(),
            }),
            Some(AdapterNote::Awake {
                conversation_id: chat,
                awake: false,
            }),
        ]
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(received.try_recv().is_err(), "a tool result became a note");
}
