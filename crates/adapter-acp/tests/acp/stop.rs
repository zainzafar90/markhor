use std::time::Duration;

use serde_json::json;
use zenro_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};

use crate::fake_acp::{FakeAcp, collect, ended, run_to_end, start};

fn group_is_gone(pgid: i32) -> bool {
    /* SAFETY: signal 0 only probes for the group */
    unsafe { libc::killpg(pgid, 0) != 0 }
}

async fn wait_until(mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..100 {
        if done() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn a_stop_sends_session_cancel_and_ends_with_the_agents_cancelled_reason() {
    let fake = FakeAcp::new(json!({ "prompt": [{ "wait_cancel": true }] }));
    let (_adapter, mut handle) = start(&fake, fake.request("long"));

    tokio::time::sleep(Duration::from_millis(300)).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events), (TurnEndStatus::Interrupted, None));
    assert!(fake.methods().contains(&"session/cancel".to_owned()));
}

#[tokio::test]
async fn an_agent_that_ignores_cancel_is_killed_after_the_grace_and_the_stop_still_lands() {
    let fake = FakeAcp::new(json!({ "prompt": [{ "sleep": 60 }] }));
    let (_adapter, mut handle) = start(&fake, fake.request("long"));
    let leader = handle.process_group.unwrap();

    tokio::time::sleep(Duration::from_millis(300)).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Interrupted);
    assert!(
        wait_until(|| group_is_gone(leader as i32)).await,
        "agent group survived"
    );
}

#[tokio::test]
async fn a_stop_before_the_prompt_never_sends_the_prompt() {
    let fake = FakeAcp::new(json!({ "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    /* the race is real: either it never sent, or the agent had already finished */
    if ended(&events).0 == TurnEndStatus::Interrupted {
        assert!(!fake.methods().contains(&"session/prompt".to_owned()));
    }
}

#[tokio::test]
async fn an_agent_killed_mid_turn_ends_unknown_and_never_completed() {
    let fake = FakeAcp::new(json!({ "prompt": [
        { "update": { "sessionUpdate": "agent_message_chunk",
                      "content": { "type": "text", "text": "half a reply" } } },
        { "die": 9 },
    ] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;
    let (status, error) = ended(&events);

    assert_eq!(status, TurnEndStatus::Unknown);
    assert!(error.unwrap().contains("mid-turn"));
    assert!(events.contains(&AdapterEvent::TextDelta("half a reply".to_owned())));
}

#[tokio::test]
async fn dropping_the_adapter_stops_a_live_turn() {
    let fake = FakeAcp::new(json!({ "prompt": [{ "sleep": 60 }] }));
    let adapter = fake.adapter();
    let mut handle = adapter.start_turn(fake.request("long")).unwrap();
    let leader = handle.process_group.unwrap();

    tokio::time::sleep(Duration::from_millis(300)).await;
    drop(adapter);

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Interrupted);
    assert!(wait_until(|| group_is_gone(leader as i32)).await);
}

#[tokio::test]
async fn a_receiver_that_goes_away_kills_the_agent_instead_of_leaking_it() {
    let fake = FakeAcp::new(json!({ "prompt": [{ "sleep": 60 }] }));
    let (_adapter, handle) = start(&fake, fake.request("long"));
    let leader = handle.process_group.unwrap();

    tokio::time::sleep(Duration::from_millis(300)).await;
    drop(handle);

    assert!(
        wait_until(|| group_is_gone(leader as i32)).await,
        "agent group leaked"
    );
}
