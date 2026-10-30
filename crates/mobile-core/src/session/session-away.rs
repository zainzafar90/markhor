use crate::cache::{cache_away, cache_away_window};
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
        let epoch = self.lock().epoch;

        self.note_return_if(epoch);
    }

    pub fn note_return_if(&self, epoch: u64) {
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

        let opened = {
            let mut state = self.lock();

            if state.epoch != epoch {
                tracing::info!(class = "stale_generation", "a stale return was ignored");

                return;
            }

            state.away.come_back(now_ms(), restored)
        };

        self.keep_window(opened);

        if opened || self.restore_saved_window() {
            self.touch();
        }
    }

    /* disk follows memory: written when a window opens, gone when it is dismissed */
    fn keep_window(&self, opened: bool) {
        let dir = &self.options.cache_dir;

        if dir.is_empty() || !opened {
            return;
        }

        let (parts, id) = {
            let state = self.lock();
            let parts = state
                .away
                .window_parts()
                .map(|(a, b, c)| (a, b, c.to_vec()));

            (
                parts,
                state.pairing.as_ref().map(|each| each.pairing_id.clone()),
            )
        };

        if let (Some((since, until, before)), Some(id)) = (parts, id)
            && let Err(error) = cache_away_window::save(dir, &id, (since, until, &before))
        {
            tracing::warn!(class = error.class(), "could not save the away window");
        }
    }

    fn restore_saved_window(&self) -> bool {
        let dir = &self.options.cache_dir;
        let id = self
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone());

        let (false, Some(id)) = (dir.is_empty(), id) else {
            return false;
        };

        match cache_away_window::load(dir, &id) {
            Ok(Some(window)) if !self.lock().away.has_window() => {
                self.lock().away.restore_window(window);

                true
            }
            Ok(_) => false,
            Err(error) => {
                tracing::warn!(class = error.class(), "could not read the away window");

                false
            }
        }
    }

    /* any tap or key while in the foreground */
    pub fn note_input(&self) {
        let opened = {
            let mut guard = self.lock();
            let state = &mut *guard;

            state.away.input(now_ms(), state.revision, &state.chats)
        };

        self.keep_window(opened);

        if opened {
            self.touch();
        }
    }

    pub fn dismiss_away(&self) {
        self.lock().away.dismiss();

        if !self.options.cache_dir.is_empty()
            && let Err(error) = cache_away_window::clear(&self.options.cache_dir)
        {
            tracing::warn!(class = error.class(), "could not clear the away window");
        }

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
