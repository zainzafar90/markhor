use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use tokio::sync::{mpsc, oneshot};

use crate::fake_claude::{collect, ended, fake, fast_timeouts, group_gone};

#[tokio::test]
async fn the_replacement_waits_for_its_owners_acknowledgment_before_sending_the_prompt() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(true, None);
    let expected = request.run_id;
    let (asked, mut requests) = mpsc::unbounded_channel();

    fake.env("FAKE_CLAUDE_LOST", "result");

    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(Arc::new(move |run, group| {
            let (ack, receiver) = oneshot::channel();

            asked.send((run, group, ack)).unwrap();

            receiver
        }));
    let mut handle = adapter.start_turn(request).unwrap();
    let (run, group, acknowledge) = tokio::time::timeout(Duration::from_secs(5), requests.recv())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(run, expected);
    assert_ne!(Some(group), handle.process_group);
    assert!(!fake.log.join("stdin").exists());

    acknowledge.send(Ok(())).unwrap();

    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn rejected_ownership_kills_the_replacement_without_sending_its_prompt() {
    let fake = fake("hang", "text-turn.jsonl");

    fake.env("FAKE_CLAUDE_LOST", "stderr");

    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(Arc::new(|_, _| {
            let (sender, receiver) = oneshot::channel();

            sender.send(Err("ownership commit refused".into())).unwrap();

            receiver
        }));
    let mut handle = adapter.start_turn(fake.request(true, None)).unwrap();
    let events = collect(&mut handle).await;

    assert!(
        matches!(ended(&events), AdapterEvent::Ended { status: TurnEndStatus::Failed, error: Some(error) }
        if error.contains("ownership commit refused"))
    );
    assert!(!fake.log.join("stdin").exists());
    let pid = fake
        .logged("spawns")
        .lines()
        .last()
        .unwrap()
        .parse()
        .unwrap();

    assert!(group_gone(pid).await);
}

#[tokio::test]
async fn cancellation_while_ownership_is_pending_never_sends_the_replacement_prompt() {
    for shutdown in [false, true] {
        let fake = fake("hang", "text-turn.jsonl");
        let (asked, mut requests) = mpsc::unbounded_channel();

        fake.env("FAKE_CLAUDE_LOST", "stderr");

        let adapter = fake
            .adapter(fast_timeouts())
            .with_process_owner(Arc::new(move |_, _| {
                let (ack, receiver) = oneshot::channel();

                asked.send(ack).unwrap();

                receiver
            }));
        let mut handle = adapter.start_turn(fake.request(true, None)).unwrap();
        let acknowledge = tokio::time::timeout(Duration::from_secs(5), requests.recv())
            .await
            .unwrap()
            .unwrap();

        if shutdown {
            drop(adapter);
        } else {
            handle.request_interrupt();
        }

        acknowledge.send(Ok(())).unwrap();

        let events = collect(&mut handle).await;

        assert!(matches!(
            ended(&events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Interrupted,
                ..
            }
        ));
        assert!(!fake.log.join("stdin").exists());
    }
}
