use std::collections::HashSet;

use markhor_contract::block::ConversationSummary;
use markhor_contract::conversation_outcome::PendingAsk;

use crate::ffi::ffi_records_inbox::{AttentionAlert, CardStatus};
use crate::inbox::inbox_card::status_of;
use crate::inbox::inbox_marks::{activity_ms, is_snoozed};

/* the ask's own id, else the output seq it raised; never a timestamp */
fn identity_of(chat: &ConversationSummary) -> String {
    match &chat.pending_ask {
        Some(PendingAsk::Approval { approval_id, .. }) => approval_id.to_string(),
        Some(PendingAsk::Question { question_id, .. }) => question_id.to_string(),
        None => format!("seq{}", chat.output_seq),
    }
}

/* a chat is told about once per ask or failure */
fn key_of(chat: &ConversationSummary, now: i64) -> Option<(String, bool)> {
    if is_snoozed(&chat.marks, chat.output_seq, now) {
        return None;
    }

    let status = status_of(chat);
    let failed = status == CardStatus::Failed;

    if !failed && status != CardStatus::NeedsYou {
        return None;
    }

    let key = format!(
        "{}:{}:{}",
        chat.conversation_id,
        if failed { "failed" } else { "asked" },
        identity_of(chat)
    );

    Some((key, failed))
}

/* new alerts, needs-you first then newest; and every key now in force */
pub fn attention_alerts(
    chats: &[ConversationSummary],
    seen: &HashSet<String>,
    now: i64,
    pairing_id: &str,
) -> (Vec<AttentionAlert>, HashSet<String>) {
    let mut found: Vec<_> = chats
        .iter()
        .filter_map(|chat| Some((chat, key_of(chat, now)?)))
        .collect();

    found.sort_by_key(|(chat, (_, failed))| {
        (*failed, std::cmp::Reverse(activity_ms(chat).unwrap_or(0)))
    });

    let keys = found.iter().map(|(_, (key, _))| key.clone()).collect();
    let alerts = found
        .into_iter()
        .filter(|(_, (key, _))| !seen.contains(key))
        .map(|(chat, (key, failed))| AttentionAlert {
            id: chat.conversation_id.to_string(),
            failed,
            key,
            pairing_id: pairing_id.to_owned(),
        })
        .collect();

    (alerts, keys)
}

#[cfg(test)]
#[path = "inbox-alerts-tests.rs"]
mod tests;
