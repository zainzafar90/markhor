use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterNote};
use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use markhor_contract::ids::ConversationId;
use tokio::sync::mpsc;

use crate::fake_codex::{collect, fake, fast_timeouts, fixtures};
use crate::warm::warm_request;

fn listed(chat: ConversationId, tasks: Vec<BackgroundTask>) -> AdapterNote {
    AdapterNote::BackgroundTasks {
        conversation_id: chat,
        tasks,
    }
}

async fn next(received: &mut mpsc::Receiver<AdapterNote>) -> AdapterNote {
    tokio::time::timeout(Duration::from_secs(5), received.recv())
        .await
        .expect("no note arrived")
        .expect("the note channel closed")
}

#[tokio::test]
async fn a_command_left_open_while_parked_is_told_and_releasing_empties_it() {
    let fake = fake("warm", "text-turn-late.jsonl");
    let frames = fixtures().join("frames").join("warm-turn.jsonl");

    fake.set_env("FAKE_CODEX_WARM_FRAMES", &frames.display().to_string());

    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());
    let (notes, mut received) = mpsc::channel(8);

    adapter.attach_notes(notes);

    let mut turn = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();

    collect(&mut turn).await;

    let sleeping = BackgroundTask {
        id: "bg_1".to_owned(),
        kind: BackgroundTaskKind::Command,
        description: "sleep 60".to_owned(),
    };

    assert_eq!(next(&mut received).await, listed(chat, vec![sleeping]));

    adapter.release_warm(chat).await.unwrap();

    assert_eq!(next(&mut received).await, listed(chat, Vec::new()));
}

#[tokio::test]
async fn a_parked_agent_with_no_open_command_tells_nothing() {
    let fake = fake("warm", "text-turn.jsonl");
    let frames = fixtures().join("frames").join("warm-turn.jsonl");

    fake.set_env("FAKE_CODEX_WARM_FRAMES", &frames.display().to_string());

    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());
    let (notes, mut received) = mpsc::channel(8);

    adapter.attach_notes(notes);

    let mut turn = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();

    collect(&mut turn).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(received.try_recv().is_err());
}
