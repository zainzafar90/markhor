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
        self.outbox.close();
        state.pairing_gen
    }

    /* a failed claim leaves the old pairing as it was */
    pub(crate) fn reopen_admission(&self, closed: u64, earlier: Option<&str>) {
        let mut state = self.lock();

        if state.pairing_gen == closed {
            state.pairing_gen -= 1;
        }

        if let Some(earlier) = earlier {
            self.outbox.open_for(earlier);
        }
    }

    /* the vault is untouched: a crash leaves the old pairing or the new one, with its sends */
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
