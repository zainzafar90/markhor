use std::time::{Duration, Instant};

use markhor_adapter_codex::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_codex::{
    collect, ended, fake, fast_timeouts, group_gone, next_event, wait_for_text,
};

fn patient() -> Timeouts {
    Timeouts {
        interrupt_grace: Duration::from_secs(3),
        ..fast_timeouts()
    }
}

#[tokio::test]
async fn a_stop_before_turn_started_waits_for_it_instead_of_being_refused_and_killed() {
    let fake = fake("early", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(patient(), fake.request(false, None));

    while !matches!(
        next_event(&mut handle).await,
        Some(AdapterEvent::SessionStarted { .. })
    ) {}

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
    assert_eq!(fake.logged("interrupted").trim(), "yes", "codex was killed");
}

#[tokio::test]
async fn a_refused_interrupt_stops_the_process_at_once_not_after_the_grace() {
    let fake = fake("refuse", "mid-turn.jsonl");
    let timeouts = patient();

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_text(&mut handle).await;

    let asked = Instant::now();

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(
        asked.elapsed() < timeouts.interrupt_grace,
        "waited the grace"
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "process group survived"
    );
}
