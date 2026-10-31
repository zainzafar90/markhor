use std::sync::{Arc, PoisonError, Weak};

use markhor_contract::event::EventEnvelope;

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_core::Session;
use crate::wire::wire_result::Failure;
use markhor_contract::reply::ErrorCode;

impl Session {
    pub fn register_chat(&self, ctx: &Arc<ChatCtx>) {
        let mut sinks = self.sinks.lock().unwrap_or_else(PoisonError::into_inner);

        sinks.retain(|each| each.strong_count() > 0);
        sinks.push(Arc::downgrade(ctx));
    }

    pub(crate) fn live_chats(&self) -> Vec<Arc<ChatCtx>> {
        let sinks = self.sinks.lock().unwrap_or_else(PoisonError::into_inner);

        sinks.iter().filter_map(Weak::upgrade).collect()
    }

    pub fn forward_event(&self, env: &EventEnvelope) {
        let Some(chat) = env.conversation_id.map(|id| id.to_string()) else {
            return;
        };

        for ctx in self.live_chats().into_iter().filter(|ctx| ctx.id == chat) {
            ctx.on_event(env.clone());
        }
    }

    /* a new journal or a cold start: every open chat re-reads its tail */
    pub fn resync_chats(&self) {
        self.live_chats().iter().for_each(ChatCtx::reload);
    }

    /* true: an unreadable outbox moved aside */
    pub fn set_aside_saved_sends(self: &Arc<Self>) -> Result<bool, CoreError> {
        let moved = self.outbox.set_aside_unreadable()?;

        self.live_chats().iter().for_each(|ctx| ctx.reseed_saved());
        self.notify_unsent();
        self.wake_delivery();

        Ok(moved)
    }

    /* a load lost to a drop or a stale link */
    pub fn reload_unloaded_chats(&self) {
        self.live_chats()
            .iter()
            .filter(|ctx| ctx.needs_load())
            .for_each(ChatCtx::reload);
    }

    pub fn chat_list_changed(&self) {
        self.live_chats()
            .iter()
            .for_each(|ctx| ctx.changed(&[ChatChange::Header, ChatChange::Composer]));
    }

    pub(crate) fn watch_drafts(self: &Arc<Self>) {
        let weak = Arc::downgrade(self);

        self.drafts.on_problem_change(Arc::new(move || {
            if let Some(session) = weak.upgrade() {
                session.draft_problem_changed();
            }
        }));
    }

    /* the composer re-reads whether drafts are being saved */
    pub fn draft_problem_changed(&self) {
        self.live_chats()
            .iter()
            .for_each(|ctx| ctx.changed(&[ChatChange::Composer]));
    }

    pub(crate) fn set_pending(&self, item: &StoredSend, next: SendState) {
        let id = item.command.command_id.to_string();

        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == item.conversation_id)
            .for_each(|ctx| ctx.pending_state(&id, next));
    }
}

/* the server named another run than the one the user saw */
pub fn run_guard(failure: &Failure) -> Option<CoreError> {
    (failure.code() == Some(ErrorCode::RunMismatch)).then_some(CoreError::RunChanged)
}
