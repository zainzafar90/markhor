use markhor_contract::block::ConversationSummary;
use markhor_contract::conversation_marks::ConversationMarks;
use markhor_contract::unix_time::unix_millis;

use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::inbox::inbox_shelf::shelves_when_quiet;

pub fn activity_ms(chat: &ConversationSummary) -> Option<i64> {
    unix_millis(&chat.last_activity_at)
}

pub fn is_unread(chat: &ConversationSummary) -> bool {
    chat.output_seq > chat.marks.seen_seq
}

pub fn is_snoozed(marks: &ConversationMarks, output_seq: u64, now: i64) -> bool {
    let Some(snooze) = &marks.snooze else {
        return false;
    };

    if output_seq > snooze.after_seq {
        return false;
    }

    match &snooze.until {
        None => true,
        Some(until) => unix_millis(until).is_some_and(|at| now < at),
    }
}

fn return_due(chat: &ConversationSummary, now: i64) -> bool {
    let until = chat.marks.snooze.as_ref().and_then(|s| s.until.as_deref());

    until.and_then(unix_millis).is_some_and(|at| at <= now)
}

pub fn is_live(chat: &ConversationSummary, now: i64, rule: &ShelfRule) -> bool {
    if is_snoozed(&chat.marks, chat.output_seq, now) {
        return false;
    }

    if return_due(chat, now) {
        return true;
    }

    /* helpers hide until they need you */
    if chat.started_by.is_some() && chat.attention.is_none() {
        return false;
    }

    !shelves_when_quiet(chat, now, rule)
}

#[cfg(test)]
#[path = "inbox-marks-tests.rs"]
mod tests;
