use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterNote};
use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use markhor_contract::ids::ConversationId;
use tokio::sync::mpsc;

use crate::fake_claude::{fake, fast_timeouts, group_gone};
use crate::warm::run;

async fn next(received: &mut mpsc::Receiver<AdapterNote>) -> AdapterNote {
    tokio::time::timeout(Duration::from_secs(5), received.recv())
        .await
        .expect("no note arrived")
        .expect("the note channel closed")
}

fn listed(chat: ConversationId, tasks: Vec<BackgroundTask>) -> AdapterNote {
    AdapterNote::BackgroundTasks {
        conversation_id: chat,
        tasks,
    }
}

fn awake_off(chat: ConversationId) -> AdapterNote {
    AdapterNote::Awake {
        conversation_id: chat,
        awake: false,
    }
}

fn dev_server() -> BackgroundTask {
    BackgroundTask {
        id: "bash_1".to_owned(),
        kind: BackgroundTaskKind::Command,
        description: "npm run dev".to_owned(),
    }
}

#[tokio::test]
async fn parking_with_background_work_tells_the_list_and_releasing_empties_it() {
    let fake = fake("warm", "background-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let (notes, mut received) = mpsc::channel(8);
    let request = fake.request(false, None);
    let chat = request.conversation_id;

    adapter.attach_notes(notes);
    run(&adapter, request).await;

    assert_eq!(next(&mut received).await, listed(chat, vec![dev_server()]));
    assert_eq!(next(&mut received).await, awake_off(chat));

    adapter.release_warm(chat).await.unwrap();

    assert_eq!(next(&mut received).await, listed(chat, Vec::new()));
    assert_eq!(next(&mut received).await, awake_off(chat));
}

#[tokio::test]
async fn a_process_that_dies_while_parked_empties_the_list() {
    let fake = fake("warm", "background-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let (notes, mut received) = mpsc::channel(8);
    let request = fake.request(false, None);
    let chat = request.conversation_id;

    adapter.attach_notes(notes);
    run(&adapter, request).await;
    next(&mut received).await;
    next(&mut received).await;

    let pid = fake.logged_pid("pid");

    unsafe { libc::kill(pid, libc::SIGKILL) };

    assert!(group_gone(pid).await, "killed process survived");
    assert_eq!(next(&mut received).await, listed(chat, Vec::new()));
    assert_eq!(next(&mut received).await, awake_off(chat));
}

#[tokio::test]
async fn parking_after_a_wakeup_call_tells_its_due_time() {
    let fake = fake("warm", "wakeup-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let (notes, mut received) = mpsc::channel(8);
    let mut request = fake.request(false, None);
    let chat = request.conversation_id;

    request.keep_warm = true;
    adapter.attach_notes(notes);
    run(&adapter, request).await;

    assert_eq!(next(&mut received).await, listed(chat, Vec::new()));
    assert_eq!(next(&mut received).await, awake_off(chat));
    assert_eq!(
        next(&mut received).await,
        AdapterNote::Wakeup {
            conversation_id: chat,
            due_ms: Some(4_102_444_800_000),
        }
    );
}
