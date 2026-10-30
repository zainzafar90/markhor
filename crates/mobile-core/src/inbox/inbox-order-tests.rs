use std::collections::HashMap;

use super::*;
use crate::inbox::inbox_card::{CardFacts, build_card};
use crate::inbox::inbox_kit::{NOW, chat, unread, waiting};
use crate::inbox::inbox_waits::observe_waits;

fn titles(cards: &[InboxCard]) -> Vec<String> {
    cards.iter().map(|card| card.title.clone()).collect()
}

fn named(
    mut chat: markhor_contract::block::ConversationSummary,
    title: &str,
) -> markhor_contract::block::ConversationSummary {
    chat.title = title.to_owned();

    chat
}

#[test]
fn triage_runs_needs_you_failed_working_done_then_the_rest() {
    use markhor_contract::block::ConversationStatus::Running;
    use markhor_contract::conversation_outcome::LastRunOutcome;
    use markhor_contract::event::RunEndStatus;

    let mut failed = named(unread(10), "failed");
    failed.last_run_outcome = Some(LastRunOutcome {
        status: RunEndStatus::Failed,
        reason: None,
    });
    let mut working = named(chat(10), "working");
    working.status = Running;
    let chats = [
        named(chat(1), "idle"),
        named(unread(2), "done"),
        working,
        failed,
        named(waiting(3), "needs you"),
    ];
    let facts = CardFacts::default();
    let mut cards: Vec<_> = chats.iter().map(|each| build_card(each, &facts)).collect();

    triage_order(&mut cards);

    assert_eq!(
        titles(&cards),
        ["needs you", "failed", "working", "done", "idle"]
    );
}

#[test]
fn within_a_group_the_newest_comes_first() {
    let facts = CardFacts::default();
    let mut cards: Vec<_> = [named(unread(30), "old"), named(unread(5), "new")]
        .iter()
        .map(|each| build_card(each, &facts))
        .collect();

    triage_order(&mut cards);

    assert_eq!(titles(&cards), ["new", "old"]);
}

#[test]
fn needs_you_chats_go_by_the_first_observed_wait_despite_later_activity() {
    let first = named(waiting(1), "first");
    let second = named(waiting(2), "second");
    let mut waits = HashMap::new();

    observe_waits(std::slice::from_ref(&first), &mut waits, NOW - 5_000);
    observe_waits(&[first.clone(), second.clone()], &mut waits, NOW);

    let facts = CardFacts {
        waits,
        ..CardFacts::default()
    };
    let mut cards = vec![build_card(&second, &facts), build_card(&first, &facts)];

    triage_order(&mut cards);

    assert_eq!(titles(&cards), ["first", "second"]);
}

#[test]
fn unobserved_waits_fall_back_to_activity_and_ties_go_oldest_activity_first() {
    let facts = CardFacts::default();
    let mut cards = vec![
        build_card(&named(waiting(1), "recent"), &facts),
        build_card(&named(waiting(9), "older"), &facts),
    ];

    triage_order(&mut cards);

    assert_eq!(titles(&cards), ["older", "recent"]);
}

#[test]
fn a_wait_ends_when_the_chat_stops_needing_you_and_restarts_fresh() {
    let asking = named(waiting(1), "ask");
    let mut waits = HashMap::new();

    observe_waits(std::slice::from_ref(&asking), &mut waits, NOW - 9_000);
    assert_eq!(waits.len(), 1);

    let mut done = asking.clone();

    done.status = markhor_contract::block::ConversationStatus::Idle;
    done.attention = None;
    observe_waits(&[done], &mut waits, NOW - 5_000);
    assert!(waits.is_empty());

    observe_waits(std::slice::from_ref(&asking), &mut waits, NOW);
    assert_eq!(waits.values().copied().collect::<Vec<_>>(), [NOW]);
}
