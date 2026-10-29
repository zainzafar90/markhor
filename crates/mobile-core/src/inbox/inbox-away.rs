use std::collections::HashMap;

use zenro_contract::block::ConversationSummary;

use crate::ffi::ffi_records_inbox::{AwayReason, AwayStop, AwaySummary, CardStatus};
use crate::inbox::inbox_card::status_of;
use crate::inbox::inbox_marks::{activity_ms, is_snoozed};

const AWAY_AFTER_MS: i64 = 30 * 60 * 1_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwayEntry {
    pub id: String,
    pub reason: AwayReason,
    pub active_at_ms: i64,
}

pub fn was_away(since: i64, until: i64) -> bool {
    until.saturating_sub(since) >= AWAY_AFTER_MS
}

/* 134 minutes reads 2h 14m */
pub fn away_label(since: i64, until: i64) -> String {
    let total = until.saturating_sub(since).max(0) / 60_000;
    let (hours, minutes) = (total / 60, total % 60);

    if hours == 0 {
        format!("{minutes}m")
    } else {
        format!("{hours}h {minutes:02}m")
    }
}

/* none when nothing changed: no row */
pub fn summary_of(entries: &[AwayEntry], since: i64, until: i64) -> Option<AwaySummary> {
    if entries.is_empty() {
        return None;
    }

    let count = |reason| {
        entries
            .iter()
            .filter(|entry| entry.reason == reason)
            .count()
    };

    Some(AwaySummary {
        label: away_label(since, until),
        since_ms: since,
        needs_you: u32::try_from(count(AwayReason::Asked)).unwrap_or(u32::MAX),
        failed: u32::try_from(count(AwayReason::Failed)).unwrap_or(u32::MAX),
        stops: entries
            .iter()
            .map(|entry| AwayStop {
                id: entry.id.clone(),
                reason: entry.reason,
            })
            .collect(),
    })
}

pub fn changed_chats(
    before: &[ConversationSummary],
    after: &[ConversationSummary],
    since: i64,
    until: i64,
) -> Vec<AwayEntry> {
    let old: HashMap<_, _> = before
        .iter()
        .map(|chat| (chat.conversation_id, chat))
        .collect();
    let mut entries: Vec<_> = after
        .iter()
        .filter_map(|chat| {
            let previous = old.get(&chat.conversation_id).copied();
            let active = activity_ms(chat).unwrap_or(0);
            let reason = reason_of(chat, previous, active, since, until)?;

            Some(AwayEntry {
                id: chat.conversation_id.to_string(),
                reason,
                active_at_ms: active,
            })
        })
        .collect();

    entries.sort_by(|a, b| {
        a.reason
            .cmp(&b.reason)
            .then(b.active_at_ms.cmp(&a.active_at_ms))
    });

    entries
}

fn reason_of(
    chat: &ConversationSummary,
    previous: Option<&ConversationSummary>,
    active: i64,
    since: i64,
    until: i64,
) -> Option<AwayReason> {
    if active > since && active <= until {
        let reason = match status_of(chat) {
            CardStatus::NeedsYou => Some(AwayReason::Asked),
            CardStatus::Failed => Some(AwayReason::Failed),
            CardStatus::Done => Some(AwayReason::Finished),
            CardStatus::Working => Some(AwayReason::Reported),
            CardStatus::Idle if chat.output_seq > previous.map_or(0, |old| old.output_seq) => {
                Some(AwayReason::Finished)
            }
            _ => None,
        };

        if reason.is_some() {
            return reason;
        }
    }

    previous
        .filter(|old| is_snoozed(&old.marks, old.output_seq, since))
        .filter(|_| !is_snoozed(&chat.marks, chat.output_seq, until))
        .map(|_| AwayReason::Back)
}

#[cfg(test)]
#[path = "inbox-away-tests.rs"]
mod tests;
