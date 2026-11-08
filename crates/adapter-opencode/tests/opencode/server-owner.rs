use std::sync::{Arc, Mutex};
use std::time::Duration;

use markhor_adapter_opencode::OpenCodeAdapter;
use markhor_contract::adapter::{Adapter, AdapterEvent, AdapterNote, TurnEndStatus};
use tokio::sync::mpsc;

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake, fast_timeouts, process_gone};

/* answers every shared-process note after delay */
pub fn recorder(
    adapter: &OpenCodeAdapter,
    delay: Duration,
    answer: Result<(), String>,
) -> Arc<Mutex<Vec<u32>>> {
    let (notes, mut noted) = mpsc::channel(8);
    let groups = Arc::new(Mutex::new(Vec::new()));
    let seen = groups.clone();

    adapter.attach_notes(notes);
    tokio::spawn(async move {
        while let Some(note) = noted.recv().await {
            if let AdapterNote::SharedProcess {
                process_group,
                recorded,
            } = note
            {
                seen.lock().unwrap().push(process_group);
                tokio::time::sleep(delay).await;
                recorded.settle(answer.clone());
            }
        }
    });

    groups
}

/* a held server has logged nothing yet */
fn session_posts(fake: &FakeOpenCode) -> usize {
    match fake.log.join("requests.jsonl").exists() {
        true => fake.calls("POST", "/api/session").len(),
        false => 0,
    }
}

#[tokio::test]
async fn a_server_is_not_used_before_its_record_is_acknowledged() {
    let fake = fake("text-turn");
    let adapter = fake.adapter(fast_timeouts());

    recorder(&adapter, Duration::from_millis(1500), Ok(()));

    let mut handle = adapter.start_turn(fake.request()).unwrap();

    tokio::time::sleep(Duration::from_millis(700)).await;
    assert_eq!(session_posts(&fake), 0, "used while unrecorded");

    let events = collect(&mut handle).await;

    assert_eq!(session_posts(&fake), 1);
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_server_that_could_not_be_recorded_fails_the_turn_and_is_killed() {
    let fake = fake("text-turn");
    let adapter = fake.adapter(fast_timeouts());
    let groups = recorder(&adapter, Duration::ZERO, Err("disk full".to_owned()));

    let mut handle = adapter.start_turn(fake.request()).unwrap();
    let events = collect(&mut handle).await;

    match ended(&events) {
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(error),
        } => assert!(error.contains("could not record"), "{error}"),
        other => panic!("expected a failed end: {other:?}"),
    }

    assert_eq!(session_posts(&fake), 0);
    let group = groups.lock().unwrap().clone();

    assert_eq!(group.len(), 1);
    assert!(process_gone(group[0] as i32).await);
    assert!(
        !fake.log.join("pid").exists(),
        "an unrecorded server must never have started"
    );
}

#[tokio::test]
async fn a_server_nobody_can_record_is_never_left_running() {
    let fake = fake("text-turn");
    let adapter = fake.adapter(fast_timeouts());
    let (notes, noted) = mpsc::channel(1);

    adapter.attach_notes(notes);
    drop(noted);

    assert!(adapter.start_turn(fake.request()).is_err());
}
