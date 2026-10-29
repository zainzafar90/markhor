use crate::chat::chat_wipe::retry_once;
use crate::ffi::ffi_error::CoreError;
use crate::pair::pair_record::Pairing;
use crate::session::session_core::Session;

impl Session {
    /* the sends the user has not seen answered survive a re-pair to the same server */
    pub(crate) fn keeps_sends_for(&self, next: &Pairing) -> bool {
        let state = self.lock();

        !self.wipe_owed()
            && state
                .pairing
                .as_ref()
                .is_some_and(|current| current.origin == next.origin)
    }

    /* admission closes first: a send now is refused, never saved under the old pairing */
    pub(crate) fn close_admission(&self) -> u64 {
        let mut state = self.lock();

        state.pairing_gen += 1;
        state.pairing_gen
    }

    /* a failed claim leaves the old pairing as it was */
    pub(crate) fn reopen_admission(&self, closed: u64) {
        let mut state = self.lock();

        if state.pairing_gen == closed {
            state.pairing_gen -= 1;
        }
    }

    /* the claim failed after the records moved: they go back under the old pairing */
    pub(crate) fn restore_sends(&self, kept: bool, earlier: Option<&str>, origin: &str) {
        let Some(earlier) = earlier.filter(|_| kept) else {
            return;
        };

        if let Err(error) = self.outbox.rebind(origin, earlier) {
            tracing::warn!(class = error.class(), "could not return the saved sends");
        }
    }

    pub(crate) fn wipe_keeping_sends(&self, next: &Pairing) -> Result<(), CoreError> {
        let epoch = self.lock().epoch;

        self.deliveries().clear();
        self.live_chats().iter().for_each(|ctx| ctx.forget());

        let storage = self.wipe_storage(epoch);
        let drafts = retry_once("drafts", || self.drafts.wipe());
        let kept = self.outbox.rebind(&next.origin, &next.pairing_id);

        storage.and(drafts).and(kept)
    }
}
