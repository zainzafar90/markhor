use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::agent_mcp::TurnSpawn;
use markhor_contract::context_window::{CompactTrigger, Compaction};
use markhor_contract::run_end::NoticeKind;

fn compact_first(fake: &crate::fake_claude::FakeClaude) -> TurnRequest {
    TurnRequest {
        spawn: TurnSpawn {
            compact_first: true,
            ..TurnSpawn::default()
        },
        ..fake.request(true, None)
    }
}

fn texts(events: &[AdapterEvent]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::TextDelta(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn a_derived_idle_compaction_runs_then_the_message_in_one_turn() {
    let fake = fake("replay", "derived-idle-compact-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), compact_first(&fake));
    let events = collect(&mut handle).await;
    let sent = fake.logged("stdin");

    assert!(sent.lines().next().unwrap_or_default().contains("/compact"));

    let compacting = events
        .iter()
        .position(|event| *event == AdapterEvent::Compacting(CompactTrigger::Idle));
    let compacted = events.iter().position(|event| {
        *event
            == AdapterEvent::Compacted(Compaction {
                before_tokens: Some(250_000),
                after_tokens: Some(18_000),
            })
    });

    assert!(compacting.is_some() && compacting < compacted);
    assert!(texts(&events).concat().contains("Back again."));
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn a_failed_idle_compaction_says_so_and_the_message_still_goes() {
    let fake = fake("replay", "derived-idle-compact-failed-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), compact_first(&fake));
    let events = collect(&mut handle).await;
    let notices: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Notice(notice) if notice.kind == NoticeKind::CompactionFailed => {
                Some(notice.text.clone())
            }
            _ => None,
        })
        .collect();

    assert_eq!(notices, vec!["Could not compact; sent as is"]);
    assert!(texts(&events).concat().contains("Still here."));
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
