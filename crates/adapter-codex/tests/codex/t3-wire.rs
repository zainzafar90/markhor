/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/{turn_interrupt,thread_fork_native_prior_turn,provider_thread_resume}/codex_transcript.ndjson */
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::context_window::ContextFill;
use markhor_contract::usage_limits::{LimitWindow, ObservedLimits};

use crate::fake_codex::{collect, ended, fake, fast_timeouts, next_event};

fn window(id: &str, label: &str, fraction: f64, resets_at: &str) -> LimitWindow {
    LimitWindow {
        id: id.into(),
        label: label.into(),
        used_fraction: Some(fraction),
        resets_at: Some(resets_at.into()),
    }
}

#[tokio::test]
async fn real_limit_frames_report_the_windows_and_drop_the_all_null_one() {
    let fake = fake("turn", "../t3/real-limits-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let limits: Vec<ObservedLimits> = collect(&mut handle)
        .await
        .into_iter()
        .filter_map(|event| match event {
            AdapterEvent::LimitsObserved(limits) => Some(limits),
            _ => None,
        })
        .collect();

    assert_eq!(
        limits,
        [ObservedLimits {
            windows: vec![
                window("codex:primary", "5-hour", 0.61, "2026-04-29T02:30:30Z"),
                window("codex:secondary", "Weekly", 0.23, "2026-05-05T05:39:50Z"),
            ],
            plan: None,
        }]
    );
}

#[tokio::test]
async fn a_stop_before_the_first_item_ends_interrupted_with_no_user_echo_text() {
    let fake = fake("interrupt", "../t3/interrupt-before-first-item.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    while !matches!(
        next_event(&mut handle).await,
        Some(AdapterEvent::SessionStarted { .. })
    ) {}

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
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::TextDelta(_))),
        "{events:?}"
    );
}

#[tokio::test]
async fn a_real_resumed_turn_streams_the_answer_and_counts_cache_apart() {
    let fake = fake("turn", "../t3/resumed-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(true, None));
    let events = collect(&mut handle).await;
    let text: String = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::TextDelta(delta) => Some(delta.as_str()),
            _ => None,
        })
        .collect();
    let run = events.iter().find_map(|event| match event {
        AdapterEvent::Usage(usage) => usage.run.clone(),
        _ => None,
    });
    let run = run.unwrap();

    assert_eq!(
        text,
        "provider thread resume fixture first turn complete\nprovider thread resume fixture second turn complete"
    );
    assert_eq!(run.uncached_input_tokens, 228);
    assert_eq!(run.cache_read_tokens, Some(21_248));
    assert_eq!(run.output_tokens, 39);
    assert!(events.contains(&AdapterEvent::Context(ContextFill {
        used_tokens: 21_515,
        window_tokens: Some(258_400),
    })));
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None
        }
    ));
}
