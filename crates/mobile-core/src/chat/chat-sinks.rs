use std::sync::{Arc, PoisonError, Weak};
use std::time::Duration;

use zenro_contract::event::EventEnvelope;

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_core::Session;
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_result::Failure;
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};
use zenro_contract::reply::ErrorCode;

impl Session {
    pub fn register_chat(&self, ctx: &Arc<ChatCtx>) {
        let mut sinks = self.sinks.lock().unwrap_or_else(PoisonError::into_inner);

        sinks.retain(|each| each.strong_count() > 0);
        sinks.push(Arc::downgrade(ctx));
    }

    fn live_chats(&self) -> Vec<Arc<ChatCtx>> {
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

    pub fn chat_list_changed(&self) {
        self.live_chats()
            .iter()
            .for_each(|ctx| ctx.changed(&[ChatChange::Header, ChatChange::Composer]));
    }

    /* unpair or 401: nothing typed or queued stays behind */
    pub fn wipe_user_data(&self) {
        if let Err(error) = self.drafts.wipe() {
            tracing::warn!(class = error.class(), "could not clear drafts");
        }

        if let Err(error) = self.outbox.wipe() {
            tracing::warn!(class = error.class(), "could not clear the outbox");
        }
    }

    fn set_pending(&self, item: &StoredSend, next: SendState) {
        let id = item.command.command_id.to_string();

        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == item.conversation_id)
            .for_each(|ctx| ctx.pending_state(&id, next));
    }

    /* sends saved before a kill go again with the same command id */
    pub fn restore_outbox(self: &Arc<Self>) {
        let Some(origin) = self
            .lock()
            .pairing
            .as_ref()
            .map(|pairing| pairing.origin.clone())
        else {
            return;
        };

        match self.outbox.pending(&origin) {
            Ok(items) => items
                .into_iter()
                .for_each(|item| self.run_outbox_item(item)),
            Err(error) => tracing::warn!(class = error.class(), "could not read the outbox"),
        }
    }

    pub fn run_outbox_item(self: &Arc<Self>, item: StoredSend) {
        let session = Arc::clone(self);

        self.handle.spawn(async move {
            session.deliver(item).await;
        });
    }

    async fn deliver(self: Arc<Self>, item: StoredSend) {
        let Ok(chat) = crate::session::session_ids::conversation_id(&item.conversation_id) else {
            return;
        };
        let Ok(transport) = self.transport() else {
            return;
        };
        let outcome = retry_idempotent(
            || writes::submit_command(&transport, chat, &item.command),
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;

        if !self.is_current(&transport) {
            return;
        }

        let command = item.command.command_id.to_string();

        match outcome {
            RetryOutcome::Ok(_) => {
                self.forget_stored(&command);
                self.set_pending(&item, SendState::Sent);
                self.request_refresh(0);
            }
            RetryOutcome::Unauthorized => {
                let _ = self.guard(&transport, Err::<(), _>(Failure::Unauthorized));
            }
            RetryOutcome::Failed(failure) => {
                tracing::debug!(class = failure.class(), "send rejected");
                self.forget_stored(&command);
                self.set_pending(&item, SendState::Failed);
            }
            RetryOutcome::Exhausted(_) => self.set_pending(&item, SendState::Unconfirmed),
        }
    }

    fn forget_stored(&self, command: &str) {
        if let Err(error) = self.outbox.remove(command) {
            tracing::warn!(class = error.class(), "could not update the outbox");
        }
    }
}

/* the server named another run than the one the user saw */
pub fn run_guard(failure: &Failure) -> Option<CoreError> {
    (failure.code() == Some(ErrorCode::RunMismatch)).then_some(CoreError::RunChanged)
}
