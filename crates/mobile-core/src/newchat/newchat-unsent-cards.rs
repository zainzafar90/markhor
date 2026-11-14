use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::ffi::ffi_records_inbox::{CardStatus, InboxCard};
use crate::inbox::inbox_agent::agent_kind;
use crate::session::session_clock::now_ms;

const TITLE_CHARS: usize = 80;
const UNSENT: &str = "Not sent. Open it to retry or discard.";
const REFUSED: &str = "Not sent. The server refused it. Open it to discard.";
const HELD: &str = "A message was not sent. Open it to retry.";

fn title_of(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|each| !each.is_empty());

    line.map_or_else(
        || "Attachment".to_owned(),
        |each| each.chars().take(TITLE_CHARS).collect(),
    )
}

pub(crate) fn note_held(cards: &mut [InboxCard], saved: &[StoredSend]) {
    let held = |card: &InboxCard| {
        saved.iter().any(|each| {
            each.phase == Phase::Held && each.create.is_none() && each.conversation_id == card.id
        })
    };

    for card in cards.iter_mut().filter(|card| held(card)) {
        card.unsent_note = Some(HELD.to_owned());
    }
}

/* unsent cards lead; a listed twin keeps notice */
pub(crate) fn merge_unsent(cards: &mut Vec<InboxCard>, unsent: Vec<InboxCard>) {
    let mut merged = Vec::with_capacity(unsent.len() + cards.len());

    for card in unsent {
        let twin = cards.iter_mut().find(|each| each.id == card.id);

        match twin {
            Some(listed) => listed.unsent_note = card.fail_reason,
            None if merged.iter().all(|each: &InboxCard| each.id != card.id) => merged.push(card),
            None => {}
        }
    }

    merged.append(cards);
    *cards = merged;
}

pub(crate) fn card_of(
    record: &StoredSend,
    harness: markhor_contract::harness::Harness,
) -> InboxCard {
    let note = match record.rejected {
        Some(_) => REFUSED,
        None => UNSENT,
    };

    InboxCard {
        server_id: String::new(),
        server_name: None,
        id: record.conversation_id.clone(),
        title: title_of(&record.command.text),
        project_id: record
            .create
            .as_ref()
            .and_then(|body| body.project_id)
            .map(|id| id.to_string()),
        project_name: None,
        agent: agent_kind(harness),
        status: CardStatus::Failed,
        steps_done: 0,
        steps_total: 0,
        active_at_ms: now_ms(),
        waiting_since_ms: None,
        ask: None,
        fail_reason: Some(note.to_owned()),
        unsent_note: None,
        changes: None,
        unread: true,
        pinned: false,
        background_tasks: 0,
    }
}
