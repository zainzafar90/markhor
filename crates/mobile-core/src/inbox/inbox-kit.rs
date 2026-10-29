use zenro_contract::block::{
    AttentionKind, ConversationList, ConversationStatus, ConversationSummary,
};
use zenro_contract::conversation_marks::Snooze;

use crate::demo::demo_fixtures::{CHATS, load};

pub const NOW: i64 = 1_793_275_200_000;
pub const MINUTE: i64 = 60_000;

fn iso(ms: i64) -> String {
    zenro_contract::usage_limits::rfc3339_from_unix(ms / 1_000).unwrap()
}

/* an idle, read chat last active `ago` minutes before NOW */
pub fn chat(ago: i64) -> ConversationSummary {
    let list: ConversationList = load("chats", CHATS).unwrap();
    let mut chat = list.conversations.into_iter().next().unwrap();

    chat.conversation_id = zenro_contract::ids::ConversationId::new_v7();
    chat.status = ConversationStatus::Idle;
    chat.attention = None;
    chat.last_activity_at = iso(NOW - ago * MINUTE);
    chat.output_seq = 10;
    chat.marks.seen_seq = 10;
    chat.marks.pinned = false;
    chat.marks.snooze = None;
    chat.last_run_outcome = None;
    chat.pending_ask = None;
    chat.started_by = None;

    chat
}

pub fn waiting(ago: i64) -> ConversationSummary {
    let mut chat = chat(ago);

    chat.status = ConversationStatus::NeedsAttention;
    chat.attention = Some(AttentionKind::Approval);

    chat
}

pub fn unread(ago: i64) -> ConversationSummary {
    let mut chat = chat(ago);

    chat.output_seq = 11;

    chat
}

pub fn snoozed_until(mut chat: ConversationSummary, until: Option<i64>) -> ConversationSummary {
    chat.marks.snooze = Some(Snooze {
        after_seq: chat.output_seq,
        until: until.map(iso),
    });

    chat
}
