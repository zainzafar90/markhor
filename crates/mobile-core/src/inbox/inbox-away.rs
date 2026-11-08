use std::collections::HashMap;

use markhor_contract::block::ConversationSummary;
use markhor_contract::ids::ConversationId;
use markhor_contract::unix_time::unix_millis;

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
                server_id: String::new(),
                reason: entry.reason,
            })
            .collect(),
    })
}

/* when each chat was seen leaving the shelf */
pub type BackTimes = HashMap<ConversationId, i64>;

fn sort_entries(entries: &mut [AwayEntry]) {
    entries.sort_by(|a, b| {
        a.reason
            .cmp(&b.reason)
            .then(b.active_at_ms.cmp(&a.active_at_ms))
    });
}

/* entries stay through the walk; newer reading replaces */
pub fn merge_found(found: &mut Vec<AwayEntry>, fresh: Vec<AwayEntry>) {
    for entry in fresh {
        match found.iter_mut().find(|each| each.id == entry.id) {
            Some(slot) => *slot = entry,
            None => found.push(entry),
        }
    }

    sort_entries(found);
}

/* no sighting: it happened while the app was killed */
pub fn missed_returns(
    before: &[ConversationSummary],
    after: &[ConversationSummary],
    (since, until): (i64, i64),
    back_at: &mut BackTimes,
) {
    for chat in after {
        let was_shelved = before
            .iter()
            .find(|old| old.conversation_id == chat.conversation_id)
            .is_some_and(|old| is_snoozed(&old.marks, old.output_seq, since));

        if was_shelved && !is_snoozed(&chat.marks, chat.output_seq, until) {
            back_at.entry(chat.conversation_id).or_insert(until);
        }
    }
}

pub fn changed_chats(
    before: &[ConversationSummary],
    after: &[ConversationSummary],
    since: i64,
    until: i64,
    back_at: &BackTimes,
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
            let back = back_at.get(&chat.conversation_id).copied();
            let reason = reason_of(chat, previous, active, (since, until), back)?;

            Some(AwayEntry {
                id: chat.conversation_id.to_string(),
                reason,
                active_at_ms: active,
            })
        })
        .collect();

    sort_entries(&mut entries);

    entries
}

/* timed wake exact; manual wake only when seen */
fn returned_at(old: &ConversationSummary, seen: Option<i64>) -> Option<i64> {
    let timed = old
        .marks
        .snooze
        .as_ref()
        .and_then(|snooze| snooze.until.as_deref())
        .and_then(unix_millis);

    timed.or(seen)
}

fn reason_of(
    chat: &ConversationSummary,
    previous: Option<&ConversationSummary>,
    active: i64,
    (since, until): (i64, i64),
    seen_back: Option<i64>,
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
        .and_then(|old| returned_at(old, seen_back))
        .filter(|at| *at > since && *at <= until)
        .map(|_| AwayReason::Back)
}

#[cfg(test)]
#[path = "inbox-away-tests.rs"]
mod tests;
