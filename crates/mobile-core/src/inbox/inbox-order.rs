use std::cmp::Ordering;

use crate::ffi::ffi_records_inbox::{CardStatus, InboxCard};

/* needs you, failed, working, done unread, then the rest */
fn rank(status: CardStatus) -> u8 {
    match status {
        CardStatus::NeedsYou => 0,
        CardStatus::Failed => 1,
        CardStatus::Working | CardStatus::Queued => 2,
        CardStatus::Done => 3,
        CardStatus::Stopped | CardStatus::Idle => 4,
    }
}

fn waited_since(card: &InboxCard) -> i64 {
    card.waiting_since_ms.unwrap_or(card.active_at_ms)
}

fn within_group(left: &InboxCard, right: &InboxCard) -> Ordering {
    if left.status == CardStatus::NeedsYou {
        return waited_since(left)
            .cmp(&waited_since(right))
            .then(left.active_at_ms.cmp(&right.active_at_ms));
    }

    right.active_at_ms.cmp(&left.active_at_ms)
}

/* oldest wait first; every other group newest first */
pub fn triage_order(cards: &mut [InboxCard]) {
    cards.sort_by(|left, right| {
        rank(left.status)
            .cmp(&rank(right.status))
            .then_with(|| within_group(left, right))
    });
}

pub fn shelf_order(cards: &mut [InboxCard]) {
    cards.sort_by_key(|card| std::cmp::Reverse(card.active_at_ms));
}

#[cfg(test)]
#[path = "inbox-order-tests.rs"]
mod tests;
