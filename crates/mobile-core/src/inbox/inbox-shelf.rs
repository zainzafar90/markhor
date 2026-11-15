use markhor_contract::block::{ConversationStatus, ConversationSummary};

use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::inbox::inbox_marks::{activity_ms, is_unread};

fn is_idle_and_read(chat: &ConversationSummary) -> bool {
    chat.status == ConversationStatus::Idle && chat.attention.is_none() && !is_unread(chat)
}

/* these stay on the deck at any age */
pub fn holds_on_deck(chat: &ConversationSummary, rule: &ShelfRule) -> bool {
    chat.marks.pinned
        || rule.keeps(&chat.conversation_id.to_string())
        || (rule.keep_open_prs && chat.open_pr)
}

/* idle, read, quiet past the setting, not held */
pub fn shelves_when_quiet(chat: &ConversationSummary, now: i64, rule: &ShelfRule) -> bool {
    let Some(after) = rule.after_ms() else {
        return false;
    };

    !holds_on_deck(chat, rule)
        && is_idle_and_read(chat)
        && activity_ms(chat).is_some_and(|at| now - at > after)
}

#[cfg(test)]
#[path = "inbox-shelf-tests.rs"]
mod tests;
