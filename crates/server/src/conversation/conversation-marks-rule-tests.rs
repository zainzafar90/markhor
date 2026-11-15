#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::conversation_marks::{ConversationMarks, MarkChange, Snooze};

use super::{MarkFacts, next_marks};

const NOW: &str = "2026-10-25T12:00:00.000Z";

fn facts() -> MarkFacts<'static> {
    MarkFacts {
        head: 50,
        output_seq: 40,
        now: NOW,
    }
}

fn seen(seen_seq: u64) -> ConversationMarks {
    ConversationMarks {
        seen_seq,
        pinned: false,
        snooze: None,
        auto_resume: false,
        keep_on_deck: false,
        order: None,
    }
}

#[test]
fn seen_moves_forward_but_an_older_device_never_moves_it_back() {
    let forward = next_marks(&seen(10), MarkChange::Seen { seq: 40 }, &facts()).unwrap();
    let back = next_marks(&seen(40), MarkChange::Seen { seq: 10 }, &facts()).unwrap();

    assert_eq!(forward.seen_seq, 40);
    assert_eq!(back, seen(40));
}

#[test]
fn seen_past_the_journal_head_is_rejected_so_a_typo_cannot_hide_future_output() {
    assert!(next_marks(&seen(0), MarkChange::Seen { seq: 51 }, &facts()).is_err());
}

#[test]
fn snooze_records_the_current_output_so_only_newer_output_wakes_it() {
    let until = Some("2026-10-26T09:00:00.000Z".to_owned());
    let next = next_marks(
        &seen(0),
        MarkChange::Snooze {
            until: until.clone(),
        },
        &facts(),
    )
    .unwrap();

    assert_eq!(
        next.snooze,
        Some(Snooze {
            after_seq: 40,
            until
        })
    );
}

#[test]
fn snooze_until_a_past_time_is_rejected_because_it_would_never_hide() {
    let change = MarkChange::Snooze {
        until: Some("2026-10-25T11:59:59.000Z".to_owned()),
    };

    assert!(next_marks(&seen(0), change, &facts()).is_err());
}

#[test]
fn wake_and_pin_leave_the_other_marks_alone() {
    let snoozed = next_marks(&seen(7), MarkChange::Snooze { until: None }, &facts()).unwrap();
    let pinned = next_marks(&snoozed, MarkChange::Pin { pinned: true }, &facts()).unwrap();
    let woken = next_marks(&pinned, MarkChange::Wake {}, &facts()).unwrap();

    assert!(pinned.snooze.is_some());
    assert_eq!(
        woken,
        ConversationMarks {
            seen_seq: 7,
            pinned: true,
            snooze: None,
            auto_resume: false,
            keep_on_deck: false,
            order: None,
        }
    );
}

#[test]
fn auto_resume_turns_on_and_off_without_touching_the_other_marks() {
    let pinned = next_marks(&seen(3), MarkChange::Pin { pinned: true }, &facts()).unwrap();
    let on = next_marks(
        &pinned,
        MarkChange::AutoResume { auto_resume: true },
        &facts(),
    )
    .unwrap();
    let off = next_marks(&on, MarkChange::AutoResume { auto_resume: false }, &facts()).unwrap();

    assert!(on.auto_resume);
    assert!(on.pinned);
    assert_eq!(off, pinned);
}

#[test]
fn keep_on_deck_turns_on_and_off_without_touching_the_other_marks() {
    let pinned = next_marks(&seen(3), MarkChange::Pin { pinned: true }, &facts()).unwrap();
    let on = next_marks(
        &pinned,
        MarkChange::KeepOnDeck { keep_on_deck: true },
        &facts(),
    )
    .unwrap();
    let off = next_marks(
        &on,
        MarkChange::KeepOnDeck {
            keep_on_deck: false,
        },
        &facts(),
    )
    .unwrap();

    assert!(on.keep_on_deck);
    assert!(on.pinned);
    assert_eq!(off, pinned);
}
