use std::time::{Duration, Instant};

use markhor_adapter_opencode::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::{NoticeKind, RunNotice};

use crate::fake_opencode::{collect, ended, fake, fast_timeouts, text_of};

fn short_silence() -> Timeouts {
    Timeouts {
        silence: Duration::from_millis(1500),
        ..fast_timeouts()
    }
}

fn notices(events: &[AdapterEvent]) -> Vec<RunNotice> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Notice(notice) => Some(notice.clone()),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn a_running_tool_holds_the_silence_watchdog() {
    let fake = fake("long-tool-turn");

    let (_adapter, mut handle) = fake.start(short_silence(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Done.");
    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                ..
            }
        ),
        "{events:?}"
    );
}

#[tokio::test]
async fn a_retry_storm_warns_once_then_gives_up_and_interrupts() {
    let fake = fake("retry-storm-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;
    let warned = notices(&events);

    assert_eq!(warned.len(), 1, "{events:?}");
    assert_eq!(warned[0].kind, NoticeKind::Retrying);
    assert!(warned[0].text.contains("attempt 3"), "{}", warned[0].text);
    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Failed,
                error: Some(error),
            } if error.contains("kept retrying") && error.contains("Overloaded")
        ),
        "{events:?}"
    );

    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}

#[tokio::test]
async fn retry_frames_alone_do_not_keep_the_watchdog_alive() {
    let fake = fake("retry-trickle-turn");
    let started = Instant::now();

    let (_adapter, mut handle) = fake.start(short_silence(), fake.request());
    let events = collect(&mut handle).await;

    assert!(
        started.elapsed() < Duration::from_millis(3500),
        "{:?}",
        started.elapsed()
    );
    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended { error: Some(error), .. } if error.starts_with("no output for")
        ),
        "{events:?}"
    );
}

#[tokio::test]
async fn a_stream_gone_quiet_during_a_tool_is_reopened_though_the_server_answers() {
    let fake = fake("stall-tool-turn");

    let (_adapter, mut handle) = fake.start(short_silence(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Done.");
    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                ..
            }
        ),
        "{events:?}"
    );
}
