use std::time::{Duration, Instant};

use markhor_adapter_codex::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::{EndReason, NoticeKind};

use crate::fake_codex::{collect, ended, fake, fast_timeouts};

fn quick_silence() -> Timeouts {
    Timeouts {
        silence: Duration::from_secs(1),
        ..fast_timeouts()
    }
}

#[tokio::test]
async fn an_open_command_holds_the_silence_watchdog_until_it_completes() {
    let fake = fake("turn", "long-tool-turn.jsonl");
    let (_adapter, mut handle) = fake.start(quick_silence(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
    assert!(events.contains(&AdapterEvent::TextDelta("Built".into())));
}

#[tokio::test]
async fn a_usage_limit_ends_classified_with_its_reset_and_retries_show_once() {
    let fake = fake("turn", "usage-limit-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let retries: Vec<&AdapterEvent> = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::Notice(notice) if notice.kind == NoticeKind::Retrying))
        .collect();
    let at = events.len() - 2;

    assert_eq!(retries.len(), 1, "one retry notice: {events:?}");
    assert_eq!(events[at], AdapterEvent::EndReason(EndReason::UsageLimit));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(
                "You've hit your usage limit. The limit resets at 2026-10-24T12:00:00Z.".into()
            ),
        }
    );
}

#[tokio::test]
async fn a_completion_with_a_lone_surrogate_still_ends_the_turn_at_once() {
    let fake = fake("turn", "surrogate-turn.jsonl");
    let begun = Instant::now();
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(
        begun.elapsed() < Duration::from_secs(4),
        "never the watchdog"
    );
    assert!(events.contains(&AdapterEvent::TextDelta("cut \u{fffd}".into())));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn an_old_codex_is_refused_with_an_upgrade_message_before_any_thread() {
    let fake = fake("turn", "text-turn.jsonl");

    fake.set_env(
        "FAKE_CODEX_USER_AGENT",
        "codex_cli_rs/0.120.3 (Mac OS 15.0; arm64)",
    );

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let methods: Vec<String> = fake
        .sent()
        .iter()
        .filter_map(|line| line["method"].as_str().map(str::to_owned))
        .collect();

    assert_eq!(methods, ["initialize"]);
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(
                "Codex 0.120.3 is too old for Markhor. Update to 0.146.0 or newer (npm install -g @openai/codex@latest)."
                    .into()
            ),
        }
    );
}

#[tokio::test]
async fn a_crash_error_carries_the_exit_status_and_a_lossy_stderr_tail() {
    let fake = fake("crash", "mid-turn.jsonl");

    fake.set_env("FAKE_CODEX_STDERR", "boom: config.toml is invalid");
    fake.set_env("FAKE_CODEX_EXIT", "7");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let expected = "agent exited mid-turn (exited with status 7)\n\nagent stderr:\n\
        boom: config.toml is invalid\n\u{fffd}\u{fffd} bad bytes\nlast line";

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(expected.into()),
        }
    );
}
