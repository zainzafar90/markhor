use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterNote};
use markhor_contract::parked_step::ParkedStep;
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

    for _ in 0..7 {
        notes.push(
            tokio::time::timeout(Duration::from_secs(5), received.recv())
                .await
                .expect("no parked note arrived")
                .expect("the note channel closed"),
        );
    }

    let burst = match &notes[3] {
        AdapterNote::ParkedStep { burst_id, .. } => *burst_id,
        other => panic!("no parked step: {other:?}"),
    };
    let step = |step| AdapterNote::ParkedStep {
        conversation_id: chat,
        burst_id: burst,
        step,
    };

    assert_eq!(
        notes,
        [
            AdapterNote::BackgroundTasks {
                conversation_id: chat,
                tasks: Vec::new(),
            },
            AdapterNote::Awake {
                conversation_id: chat,
                awake: false,
            },
            AdapterNote::Awake {
                conversation_id: chat,
                awake: true,
            },
            step(ParkedStep::Call {
                tool_id: "toolu_wread".to_owned(),
                name: "Read".to_owned(),
                input: r#"{"file_path":"output"}"#.to_owned(),
            }),
            step(ParkedStep::Result {
                tool_id: "toolu_wread".to_owned(),
                is_error: false,
                output: "finished".to_owned(),
                images: Vec::new(),
            }),
            AdapterNote::ParkedReply {
                conversation_id: chat,
                text: "The task is done.".to_owned(),
            },
            AdapterNote::Awake {
                conversation_id: chat,
                awake: false,
            },
        ]
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(received.try_recv().is_err(), "an extra note arrived");
}
