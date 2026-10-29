use zenro_contract::block::ConversationSummary;
use zenro_contract::conversation_marks::ConversationMarks;
use zenro_contract::unix_time::unix_millis;

pub const SETTLED_AFTER_MS: i64 = 3 * 24 * 60 * 60 * 1000;
pub const QUIET_AFTER_MS: i64 = 2 * 60 * 60 * 1000;

pub fn activity_ms(chat: &ConversationSummary) -> Option<i64> {
    unix_millis(&chat.last_activity_at)
}

/* output newer than the shared seen point */
pub fn is_unread(chat: &ConversationSummary) -> bool {
    chat.output_seq > chat.marks.seen_seq
}

/* newer output or the wake time ends it */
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

fn is_idle_and_read(chat: &ConversationSummary) -> bool {
    use zenro_contract::block::ConversationStatus::Idle;

    chat.status == Idle && chat.attention.is_none() && !is_unread(chat)
}

/* idle, read, needs nothing, quiet for three days */
pub fn is_settled(chat: &ConversationSummary, now: i64) -> bool {
    is_idle_and_read(chat) && activity_ms(chat).is_some_and(|at| now - at > SETTLED_AFTER_MS)
}

/* a read, idle chat quiet for over two hours */
fn went_quiet(chat: &ConversationSummary, now: i64) -> bool {
    if chat.marks.pinned || !is_idle_and_read(chat) {
        return false;
    }

    now - activity_ms(chat).unwrap_or(0) > QUIET_AFTER_MS
}

/* live chats are the inbox; the rest sit on the shelf */
pub fn is_live(chat: &ConversationSummary, now: i64) -> bool {
    if is_snoozed(&chat.marks, chat.output_seq, now) {
        return false;
    }

    if return_due(chat, now) {
        return true;
    }

    /* an agent's helper lives under its parent until it needs you */
    if chat.started_by.is_some() && chat.attention.is_none() {
        return false;
    }

    chat.marks.pinned || (!is_settled(chat, now) && !went_quiet(chat, now))
}

#[cfg(test)]
#[path = "inbox-marks-tests.rs"]
mod tests;
