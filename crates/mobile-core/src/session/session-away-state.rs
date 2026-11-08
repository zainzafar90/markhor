use std::collections::HashSet;

use markhor_contract::block::ConversationSummary;
use markhor_contract::ids::ConversationId;

use crate::ffi::ffi_records_inbox::AwaySummary;
use crate::inbox::inbox_away::{
    AwayEntry, BackTimes, changed_chats, merge_found, missed_returns, summary_of, was_away,
};
use crate::inbox::inbox_marks::is_snoozed;

struct Window {
    since: i64,
    until: i64,
    before: Vec<ConversationSummary>,
    found: Vec<AwayEntry>,
}

pub struct Left {
    pub at: i64,
    pub chats: Vec<ConversationSummary>,
}

#[derive(Default)]
pub struct AwayState {
    left: Option<Left>,
    window: Option<Window>,
    last_input: i64,
    at_input: Vec<ConversationSummary>,
    at_input_revision: Option<u64>,
    shelved: HashSet<ConversationId>,
    back_at: BackTimes,
}

impl AwayState {
    pub fn summary(&mut self, chats: &[ConversationSummary], now: i64) -> Option<AwaySummary> {
        self.note_returns(chats, now);

        let window = self.window.as_mut()?;

        missed_returns(
            &window.before,
            chats,
            (window.since, window.until),
            &mut self.back_at,
        );

        let fresh = changed_chats(
            &window.before,
            chats,
            window.since,
            window.until,
            &self.back_at,
        );

        merge_found(&mut window.found, fresh);

        summary_of(&window.found, window.since, window.until)
    }

    /* first seen off the shelf keeps that time */
    fn note_returns(&mut self, chats: &[ConversationSummary], now: i64) {
        let mut shelved = HashSet::new();

        for chat in chats {
            let id = chat.conversation_id;

            if is_snoozed(&chat.marks, chat.output_seq, now) {
                self.back_at.remove(&id);
                shelved.insert(id);
            } else if self.shelved.contains(&id) {
                self.back_at.insert(id, now);
            }
        }

        self.shelved = shelved;
    }

    pub fn leave(&mut self, now: i64, chats: &[ConversationSummary]) -> &Left {
        self.left.get_or_insert_with(|| Left {
            at: now,
            chats: chats.to_vec(),
        })
    }

    pub fn come_back(&mut self, now: i64, restored: Option<Left>) -> bool {
        self.last_input = now;
        self.at_input_revision = None;

        match self
            .left
            .take()
            .or(restored)
            .filter(|each| was_away(each.at, now))
        {
            Some(each) => {
                self.open(each.at, now, each.chats);

                true
            }
            None => false,
        }
    }

    /* 30 quiet minutes then input ends an away */
    pub fn input(&mut self, now: i64, revision: u64, chats: &[ConversationSummary]) -> bool {
        let quiet = self.left.is_none() && self.last_input > 0 && was_away(self.last_input, now);

        if quiet {
            let before = std::mem::take(&mut self.at_input);

            self.open(self.last_input, now, before);
        }

        self.last_input = now;

        if quiet || self.at_input_revision != Some(revision) {
            self.at_input = chats.to_vec();
            self.at_input_revision = Some(revision);
        }

        quiet
    }

    fn open(&mut self, since: i64, until: i64, before: Vec<ConversationSummary>) {
        self.window = Some(Window {
            since,
            until,
            before,
            found: Vec::new(),
        });
    }

    /* the open window, for the disk */
    pub fn window_parts(&self) -> Option<(i64, i64, &[ConversationSummary])> {
        let window = self.window.as_ref()?;

        Some((window.since, window.until, &window.before))
    }

    /* unless a newer window is open */
    pub fn restore_window(&mut self, (since, until, before): (i64, i64, Vec<ConversationSummary>)) {
        if self.window.is_none() {
            self.open(since, until, before);
        }
    }

    pub fn has_window(&self) -> bool {
        self.window.is_some()
    }

    pub fn dismiss(&mut self) {
        self.window = None;
    }

    pub fn pretend(&mut self, since: i64, until: i64) {
        self.open(since, until, Vec::new());
    }
}

#[cfg(test)]
#[path = "session-away-state-tests.rs"]
mod tests;
