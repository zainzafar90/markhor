use zenro_contract::block::ConversationSummary;

use crate::cache::cache_away;
use crate::ffi::ffi_records_inbox::AwaySummary;
use crate::inbox::inbox_away::{changed_chats, summary_of, was_away};
use crate::session::session_clock::now_ms;
use crate::session::session_core::Session;

struct Window {
    since: i64,
    until: i64,
    before: Vec<ConversationSummary>,
}

/* the chats as they were when the app went to the background */
struct Left {
    at: i64,
    chats: Vec<ConversationSummary>,
}

#[derive(Default)]
pub struct AwayState {
    left: Option<Left>,
    window: Option<Window>,
}

impl AwayState {
    pub fn summary(&self, chats: &[ConversationSummary]) -> Option<AwaySummary> {
        let window = self.window.as_ref()?;
        let entries = changed_chats(&window.before, chats, window.since, window.until);

        summary_of(&entries, window.since, window.until)
    }

    fn leave(&mut self, now: i64, chats: &[ConversationSummary]) -> i64 {
        self.left
            .get_or_insert_with(|| Left {
                at: now,
                chats: chats.to_vec(),
            })
            .at
    }

    fn come_back(&mut self, now: i64, restored: Option<(i64, Vec<ConversationSummary>)>) -> bool {
        let left = self
            .left
            .take()
            .or_else(|| restored.map(|(at, chats)| Left { at, chats }));

        match left.filter(|each| was_away(each.at, now)) {
            Some(each) => {
                self.window = Some(Window {
                    since: each.at,
                    until: now,
                    before: each.chats,
                });

                true
            }
            None => false,
        }
    }
}

impl Session {
    pub fn note_leave(&self) {
        let now = now_ms();
        let (at, origin) = {
            let mut state = self.lock();
            let chats = state.chats.clone();
            let at = state.away.leave(now, &chats);

            (at, state.pairing.as_ref().map(|each| each.origin.clone()))
        };
        let dir = &self.options.cache_dir;

        if let (false, Some(origin)) = (dir.is_empty(), origin)
            && let Err(error) = cache_away::save(dir, &origin, at)
        {
            tracing::warn!(class = error.class(), "could not save the away time");
        }
    }

    pub fn note_return(&self) {
        let dir = &self.options.cache_dir;
        let origin = self.lock().pairing.as_ref().map(|each| each.origin.clone());
        let saved = match (dir.is_empty(), &origin) {
            (false, Some(origin)) => cache_away::take(dir, origin).unwrap_or_else(|error| {
                tracing::warn!(class = error.class(), "could not read the away time");

                None
            }),
            _ => None,
        };
        let mut state = self.lock();
        let restored = saved.map(|at| (at, state.chats.clone()));

        if state.away.come_back(now_ms(), restored) {
            drop(state);
            self.touch();
        }
    }

    pub fn dismiss_away(&self) {
        self.lock().away.window = None;
        self.touch();
    }

    /* demo only: pretend the phone was put down for a while */
    pub fn fake_away(&self, minutes: u32) {
        if !self.demo {
            return;
        }

        let now = now_ms();

        self.lock().away.window = Some(Window {
            since: now - i64::from(minutes) * 60_000,
            until: now,
            before: Vec::new(),
        });
        self.touch();
    }
}

#[cfg(test)]
#[path = "session-away-tests.rs"]
mod tests;
