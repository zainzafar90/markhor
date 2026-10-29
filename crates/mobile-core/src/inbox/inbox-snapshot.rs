use zenro_contract::block::ConversationSummary;

use crate::ffi::ffi_records_inbox::InboxCard;
use crate::inbox::inbox_card::{CardFacts, build_card};
use crate::inbox::inbox_marks::is_live;
use crate::inbox::inbox_order::{shelf_order, triage_order};

/* cards for live chats in triage order, the rest on the shelf */
pub fn split_cards(
    chats: &[ConversationSummary],
    facts: &CardFacts,
    now: i64,
) -> (Vec<InboxCard>, Vec<InboxCard>) {
    let (live, rest): (Vec<_>, Vec<_>) = chats.iter().partition(|chat| is_live(chat, now));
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
