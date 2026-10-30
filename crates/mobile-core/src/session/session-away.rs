use crate::cache::cache_away;
use crate::session::session_away_state::Left;
use crate::session::session_clock::now_ms;
use crate::session::session_core::Session;

impl Session {
    pub fn note_leave(&self) {
        let now = now_ms();
        let (left, id) = {
            let mut state = self.lock();
            let chats = state.chats.clone();
            let left = state.away.leave(now, &chats);
            let left = Left {
                at: left.at,
                chats: left.chats.clone(),
            };

            (
                left,
                state.pairing.as_ref().map(|each| each.pairing_id.clone()),
            )
        };
        let dir = &self.options.cache_dir;

        if let (false, Some(id)) = (dir.is_empty(), id)
            && let Err(error) = cache_away::save(dir, &id, left.at, &left.chats)
        {
            tracing::warn!(class = error.class(), "could not save the away time");
        }
    }

    pub fn note_return(&self) {
        let dir = &self.options.cache_dir;
        let id = self
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone());
        let saved = match (dir.is_empty(), &id) {
            (false, Some(id)) => cache_away::take(dir, id).unwrap_or_else(|error| {
                tracing::warn!(class = error.class(), "could not read the away time");

                None
            }),
            _ => None,
        };
        let restored = saved.map(|(at, chats)| Left { at, chats });

        if self.lock().away.come_back(now_ms(), restored) {
            self.touch();
        }
    }

    /* any tap or key while in the foreground */
    pub fn note_input(&self) {
        let opened = {
            let mut guard = self.lock();
            let state = &mut *guard;

            state.away.input(now_ms(), state.revision, &state.chats)
        };

        if opened {
            self.touch();
        }
    }

    pub fn dismiss_away(&self) {
        self.lock().away.dismiss();
        self.touch();
    }

    /* demo only: pretend the phone was put down for a while */
    pub fn fake_away(&self, minutes: u32) {
        if !self.demo {
            return;
        }

        let now = now_ms();

        self.lock()
            .away
            .pretend(now - i64::from(minutes) * 60_000, now);
        self.touch();
    }
}

#[cfg(test)]
#[path = "session-away-tests.rs"]
mod tests;
