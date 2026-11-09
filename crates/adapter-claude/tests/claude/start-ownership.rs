use std::sync::Arc;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use tokio::sync::{mpsc, oneshot};

use crate::fake_claude::{collect, ended, fake, fast_timeouts};

#[tokio::test]
async fn the_first_prompt_waits_for_the_group_to_be_recorded() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(false, None);
    let expected = request.run_id;
    let (asked, mut seen) = mpsc::unbounded_channel();
    let log = fake.log.clone();
    let adapter = fake
        .adapter(fast_timeouts())
        .with_start_owner(Arc::new(move |run, group| {
            asked
                .send((run, group, log.join("stdin").exists()))
                .unwrap();

            let (sender, receiver) = oneshot::channel();

            sender.send(Ok(())).unwrap();

            receiver
        }));
    let mut handle = adapter.start_turn(request).unwrap();
    let events = collect(&mut handle).await;
    let (run, group, prompt_written) = seen.recv().await.unwrap();

    assert_eq!(run, expected);
    assert_eq!(Some(group), handle.process_group);
    assert!(!prompt_written);
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_refused_record_ends_the_turn_without_a_prompt() {
    let fake = fake("replay", "text-turn.jsonl");
    let adapter = fake
        .adapter(fast_timeouts())
        .with_start_owner(Arc::new(|_, _| {
            let (sender, receiver) = oneshot::channel();

            sender.send(Err("record refused".into())).unwrap();

            receiver
        }));
    let mut handle = adapter.start_turn(fake.request(false, None)).unwrap();
    let events = collect(&mut handle).await;

    assert!(
        matches!(ended(&events), AdapterEvent::Ended { status: TurnEndStatus::Failed, error: Some(error) }
        if error.contains("record refused"))
    );
    assert!(!fake.log.join("stdin").exists());
}
