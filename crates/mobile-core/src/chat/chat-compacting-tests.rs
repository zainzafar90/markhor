use markhor_contract::context_window::{Compacted, Compaction};
use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::BlockId;

use super::*;

fn manual() -> Event {
    Event::RunCompacting {
        trigger: CompactTrigger::Manual,
    }
}

fn auto() -> Event {
    Event::RunCompacting {
        trigger: CompactTrigger::Auto,
    }
}

fn boundary() -> Event {
    Event::RunCompacted(Compacted {
        block_id: BlockId("cmp:r:0".into()),
        compaction: Compaction {
            before_tokens: Some(120_000),
            after_tokens: Some(18_000),
        },
        trigger: None,
    })
}

fn ended(status: RunEndStatus) -> Event {
    Event::RunEnded {
        status,
        error: None,
        reason: None,
        account: None,
    }
}

/* same vectors as the web compacting tests */
fn after(events: &[Event]) -> Option<CompactTrigger> {
    events.iter().fold(None, next_compacting)
}

#[test]
fn not_compacting() {
    assert_eq!(after(&[]), None);
}

#[test]
fn manual_compaction() {
    assert_eq!(after(&[manual()]), Some(CompactTrigger::Manual));
}

#[test]
fn auto_mid_turn() {
    assert_eq!(after(&[auto()]), Some(CompactTrigger::Auto));
}

#[test]
fn ended_by_boundary() {
    assert_eq!(after(&[auto(), boundary()]), None);
}

#[test]
fn ended_by_run_end_without_a_boundary() {
    assert_eq!(after(&[manual(), ended(RunEndStatus::Failed)]), None);
}

#[test]
fn interrupted() {
    assert_eq!(after(&[auto(), ended(RunEndStatus::Interrupted)]), None);
}

#[test]
fn an_unrelated_event_keeps_the_state() {
    let usage = Event::RunCommandsChanged {};

    assert_eq!(
        next_compacting(Some(CompactTrigger::Auto), &usage),
        Some(CompactTrigger::Auto)
    );
}

#[test]
fn only_a_running_word_or_thought_turns_into_compacting() {
    let word = WaitState::Word { turn: "t".into() };
    let thinking = WaitState::Thinking {
        turn: "t".into(),
        size: 3,
    };

    assert_eq!(
        with_compacting(word.clone(), true),
        WaitState::Compacting { turn: "t".into() }
    );
    assert_eq!(
        with_compacting(thinking, true),
        WaitState::Compacting { turn: "t".into() }
    );
    assert_eq!(with_compacting(word.clone(), false), word);
    assert_eq!(with_compacting(WaitState::Queued, true), WaitState::Queued);
    assert_eq!(with_compacting(WaitState::None, true), WaitState::None);
}

#[test]
fn an_idle_compaction_says_it_came_before_sending() {
    assert_eq!(
        compaction_label(Some(120_000), Some(18_000), Some(CompactTrigger::Idle)),
        "Context compacted before sending \u{b7} 120K \u{2192} 18K"
    );
    assert_eq!(
        compaction_label(None, None, Some(CompactTrigger::Idle)),
        "Context compacted before sending"
    );
    assert_eq!(
        compaction_label(None, None, Some(CompactTrigger::Manual)),
        "Context compacted"
    );
}

#[test]
fn the_line_counts_seconds() {
    assert_eq!(
        compacting_line(12),
        "12s \u{00B7} compacting context\u{2026}"
    );
}

#[test]
fn dividers_read_as_the_shared_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!(
        "../../../contract/fixtures/vectors/compaction-text.json"
    ))
    .unwrap();

    for row in vectors["dividers"].as_array().unwrap() {
        let trigger = row["idle"]
            .as_bool()
            .unwrap()
            .then_some(CompactTrigger::Idle);

        assert_eq!(
            compaction_label(row["before"].as_u64(), row["after"].as_u64(), trigger),
            row["text"].as_str().unwrap()
        );
    }
}
