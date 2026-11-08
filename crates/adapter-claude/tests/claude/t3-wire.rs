/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/{claude_background_task_after_root,simple,thread_fork_native_fork_local_rollback}/claude_transcript.ndjson */
use std::time::{Duration, Instant};

use markhor_adapter_claude::ClaudeAdapter;
use markhor_contract::adapter::{Adapter, AdapterEvent};
use markhor_contract::ids::ConversationId;
use markhor_contract::usage_limits::{LimitWindow, ObservedLimits};

use crate::fake_claude::{collect, fake, fast_timeouts};
use crate::warm::{parked_then_completed, run};

async fn idle_within(adapter: &ClaudeAdapter, chat: ConversationId) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);

    while Instant::now() < deadline {
        if adapter.warm_activity(chat).is_some_and(|a| !a.busy) {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn real_tasks_change_after_the_result_parks_then_goes_idle() {
    let fake = fake("warm", "../t3/background-after-root.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let request = fake.request(false, None);
    let chat = request.conversation_id;

    let (_, events) = run(&adapter, request).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert!(
        idle_within(&adapter, chat).await,
        "empty task list never idled the chat"
    );

    adapter.release_warm(chat).await.unwrap();
}

async fn limits_of(frames: &str) -> Vec<ObservedLimits> {
    let fake = fake("replay", frames);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    collect(&mut handle)
        .await
        .into_iter()
        .filter_map(|event| match event {
            AdapterEvent::LimitsObserved(limits) => Some(limits),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn a_real_bare_allowed_event_reports_nothing() {
    assert_eq!(limits_of("../t3/simple-bare-limit.jsonl").await, []);
}

#[tokio::test]
async fn a_real_reset_only_event_keeps_the_window_without_a_fraction() {
    let window = LimitWindow {
        id: "five_hour".into(),
        label: "5-hour".into(),
        used_fraction: None,
        resets_at: Some("2026-05-27T01:40:00Z".into()),
    };

    assert_eq!(
        limits_of("../t3/reset-limit.jsonl").await,
        [ObservedLimits {
            windows: vec![window],
            plan: None,
        }]
    );
}
