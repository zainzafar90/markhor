use std::sync::atomic::Ordering;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_open::seed_pending;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_rows::RowStore;
use crate::chat::chat_state::Live;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;

/* a failed delete retries once before reporting */
pub fn retry_once(what: &str, wipe: impl Fn() -> Result<(), CoreError>) -> Result<(), CoreError> {
    wipe().or_else(|error| {
        tracing::warn!(class = error.class(), what, "wipe failed; trying again");

        wipe()
    })
}

impl ChatCtx {
    /* nothing of the old chat stays readable */
    pub fn forget(&self) {
        let mut state = self.lock();

        state.rows = RowStore::default();
        state.older.clear();
        state.queued.clear();
        state.failed.clear();
        state.live = Live::default();
        state.running = false;
        state.run_id = None;
        state.stopping = false;
        state.turn_text = Some(String::new());
        state.context = None;
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Header, ChatChange::Composer]);
    }
}

impl ChatCtx {
    /* a failed re-pair keeps this handle's pairing */
    pub fn resume_after_failed_pair(&self) {
        self.draft_gen
            .store(self.session.drafts.generation(), Ordering::SeqCst);
        self.lock().live.pending.clear();
        seed_pending(self);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }
}

impl Session {
    /* unpair or 401: nothing typed or queued remains */
    pub fn wipe_user_data(&self) -> Result<(), CoreError> {
        self.deliveries().clear();
        self.live_chats().iter().for_each(|ctx| ctx.forget());

        let drafts = retry_once("drafts", || self.drafts.wipe());
        let outbox = retry_once("outbox", || self.outbox.wipe());

        drafts.and(outbox)
    }
}
