use std::time::Duration;

use zenro_adapter_pi::Timeouts;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_pi::{FakePi, collect, ended, fake, fast_timeouts, group_gone};

async fn detached_group(fake: &FakePi) -> i32 {
    while !fake.log.join("detached").exists() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    fake.logged_pid("detached")
}

fn failed(error: &str) -> AdapterEvent {
    AdapterEvent::Ended {
        status: TurnEndStatus::Failed,
        error: Some(error.into()),
    }
}

#[tokio::test]
async fn a_crash_takes_the_detached_tool_group_down() {
    let fake = fake("detached-crash", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), failed("agent exited mid-turn"));
    assert!(
        group_gone(detached_group(&fake).await).await,
        "detached tool survived pi's crash"
    );
}

#[tokio::test]
async fn the_watchdog_takes_the_detached_tool_group_down() {
    let fake = fake("detached", "mid-turn.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(1500),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), failed("no output for 1.5s"));
    assert!(
        group_gone(detached_group(&fake).await).await,
        "detached tool survived the watchdog"
    );
}

#[tokio::test]
async fn an_escalated_interrupt_takes_the_detached_tool_group_down() {
    let fake = fake("detached", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let group = detached_group(&fake).await;

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert!(
        group_gone(group).await,
        "detached tool survived the interrupt"
    );
}
