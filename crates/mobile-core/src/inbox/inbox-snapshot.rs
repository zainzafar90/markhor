use markhor_contract::block::ConversationSummary;

use crate::ffi::ffi_records_inbox::InboxCard;
use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::inbox::inbox_card::{CardFacts, build_card};
use crate::inbox::inbox_marks::is_live;
use crate::inbox::inbox_order::{shelf_order, triage_order};

pub fn split_cards(
    chats: &[ConversationSummary],
    facts: &CardFacts,
    now: i64,
    rule: &ShelfRule,
) -> (Vec<InboxCard>, Vec<InboxCard>) {
    let (live, rest): (Vec<_>, Vec<_>) = chats.iter().partition(|chat| is_live(chat, now, rule));
    let mut cards: Vec<_> = live
        .into_iter()
        .map(|chat| build_card(chat, facts))
        .collect();
    let mut shelf: Vec<_> = rest
        .into_iter()
        .map(|chat| build_card(chat, facts))
        .collect();

    triage_order(&mut cards);
    shelf_order(&mut shelf);

    (cards, shelf)
}
