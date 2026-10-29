use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_rows::RowStore;
use crate::chat::chat_state::Live;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;

/* a failed delete is tried once more before it is reported */
pub fn retry_once(what: &str, wipe: impl Fn() -> Result<(), CoreError>) -> Result<(), CoreError> {
    wipe().or_else(|error| {
        tracing::warn!(class = error.class(), what, "wipe failed; trying again");

        wipe()
    })
}

impl ChatCtx {
    /* the pairing ended: nothing of the old chat stays readable */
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

impl Session {
    /* unpair or 401: nothing typed or queued stays behind */
    pub fn wipe_user_data(&self) -> Result<(), CoreError> {
        self.deliveries().clear();
        self.live_chats().iter().for_each(|ctx| ctx.forget());

        let drafts = retry_once("drafts", || self.drafts.wipe());
        let outbox = retry_once("outbox", || self.outbox.wipe());

        drafts.and(outbox)
    }
}
