use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use markhor_contract::ids::ConversationId;

use crate::fake_codex::{collect, ended, fake, fast_timeouts, process_gone, wait_for_text};
use crate::warm::{parked_then_completed, spawns, warm_fake, warm_request};

#[tokio::test]
async fn an_interrupted_turn_never_parks_so_its_process_ends() {
    let fake = fake("interrupt", "mid-turn.jsonl");
    let request = warm_request(&fake, ConversationId::new_v7(), "Say hello", true);

    let (adapter, mut handle) = fake.start(fast_timeouts(), request);

    wait_for_text(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(!events.contains(&AdapterEvent::Parked));
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
    assert!(adapter.warm_chats().is_empty());
    assert!(
        process_gone(fake.logged_pid("pid")).await,
        "process survived"
    );
}

#[tokio::test]
async fn releasing_a_warm_chat_ends_its_parked_process() {
    let fake = warm_fake();
    let chat = ConversationId::new_v7();

    let (adapter, mut handle) = fake.start(fast_timeouts(), warm_request(&fake, chat, "Hi", true));

    assert!(parked_then_completed(&collect(&mut handle).await));

    adapter.release_warm(chat).await.unwrap();

    assert!(adapter.warm_chats().is_empty());
    assert!(
        process_gone(fake.logged_pid("pid")).await,
        "process survived"
    );
}

#[tokio::test]
async fn dropping_the_adapter_ends_parked_processes() {
    let fake = warm_fake();
    let chat = ConversationId::new_v7();

    let (adapter, mut handle) = fake.start(fast_timeouts(), warm_request(&fake, chat, "Hi", true));

    assert!(parked_then_completed(&collect(&mut handle).await));

    drop(adapter);

    assert!(
        process_gone(fake.logged_pid("pid")).await,
        "process survived"
    );
}

#[tokio::test]
async fn a_dead_parked_process_is_dropped_and_the_next_turn_resumes_cold() {
    let fake = warm_fake();
    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());

    let mut first = adapter
        .start_turn(warm_request(&fake, chat, "Hi", true))
        .unwrap();

    assert!(parked_then_completed(&collect(&mut first).await));

    unsafe { libc::kill(fake.logged_pid("pid"), libc::SIGKILL) };

    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);

    while !adapter.warm_chats().is_empty() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "dead agent still warm"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let mut second = adapter
        .start_turn(warm_request(&fake, chat, "Again", false))
        .unwrap();
    let events = collect(&mut second).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 2);
    assert_ne!(second.process_group, first.process_group);
    assert!(
        fake.sent()
            .iter()
            .any(|line| line["method"] == "thread/resume")
    );
}
