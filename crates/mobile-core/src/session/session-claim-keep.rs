use crate::chat::chat_wipe::retry_once;
use crate::ffi::ffi_error::CoreError;
use crate::pair::pair_record::Pairing;
use crate::session::session_core::Session;

impl Session {
    /* sends survive same-server re-pairs the vault still backs */
    pub(crate) fn keeps_sends_for(
        &self,
        next: &Pairing,
        same_server: bool,
        found: Option<&str>,
    ) -> bool {
        let state = self.lock();

        !self.wipe_owed()
            && state.pairing.as_ref().is_some_and(|current| {
                Some(current.credential_id.as_str()) == found
                    && (same_server || current.origin == next.origin)
            })
    }

    /* sends never save under the old pairing */
    pub(crate) fn close_admission(&self) -> u64 {
        let mut state = self.lock();

        state.pairing_gen += 1;
        self.outbox.close();
        state.pairing_gen
    }

    /* a failed claim leaves the old pairing intact */
    pub(crate) fn reopen_admission(&self, closed: u64, earlier: Option<&str>) {
        let mut state = self.lock();

        if state.pairing_gen == closed {
            state.pairing_gen -= 1;
        }

        if let Some(earlier) = earlier {
            self.outbox.open_for(earlier);
        }

        drop(state);
        self.live_chats()
            .iter()
            .for_each(|ctx| ctx.resume_after_failed_pair());
    }

    /* vault untouched, so a crash keeps one pairing */
    pub(crate) fn clean_keeping_sends(&self) -> Result<(), CoreError> {
        let epoch = self.lock().epoch;

        self.deliveries().clear();
        self.live_chats().iter().for_each(|ctx| ctx.forget());

        let caches = self.wipe_caches(epoch);
        let drafts = retry_once("drafts", || self.drafts.wipe());
        let held = self.outbox.hold_all();

        caches.and(drafts).and(held)
    }
}
