use std::sync::{Arc, Weak};
use std::time::Duration;

use markhor_contract::ids::ConversationId;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_live_apply::learn_turn;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Pinned;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_api_reads::PAGE_LIMIT;
use crate::wire::wire_backoff::backoff_delay_ms;

const MAX_PROMPT_PAGES: usize = 4;
pub const LOAD_TRIES: u32 = 5;

/* holds no chat while waiting; closing ends it */
pub(crate) async fn load_with_retry(chat: Weak<ChatCtx>) {
    for attempt in 0..LOAD_TRIES {
        let Some(ctx) = chat.upgrade() else {
            return;
        };

        if attempt > 0 && !ctx.needs_load() {
            return;
        }

        match ctx.load_tail().await {
            Ok(()) | Err(CoreError::Unpaired) => return,
            Err(error) => tracing::debug!(class = error.class(), attempt, "chat load failed"),
        }

        drop(ctx);
        tokio::time::sleep(Duration::from_millis(backoff_delay_ms(attempt))).await;
    }
}

impl ChatCtx {
    pub fn chat_id(&self) -> Result<ConversationId, CoreError> {
        conversation_id(&self.id)
    }

    pub fn pinned(&self) -> Result<Pinned, CoreError> {
        self.identity().map(|(pinned, _)| pinned)
    }

    /* generation, transport and token are read together */
    pub fn identity(&self) -> Result<(Pinned, String), CoreError> {
        let state = self.session.lock();

        if state.pairing_gen != self.epoch {
            return Err(CoreError::Unpaired);
        }

        let transport = state.transport.clone().ok_or(CoreError::Unpaired)?;
        let token = state
            .pairing
            .as_ref()
            .and_then(|pairing| pairing.token.clone())
            .unwrap_or_default();

        Ok((
            Pinned {
                transport,
                epoch: state.epoch,
            },
            token,
        ))
    }

    pub fn origin(&self) -> Option<String> {
        self.session
            .lock()
            .pairing
            .as_ref()
            .map(|pairing| pairing.origin.clone())
    }

    pub fn pairing_id(&self) -> Option<String> {
        self.session
            .lock()
            .pairing
            .as_ref()
            .map(|pairing| pairing.pairing_id.clone())
    }

    pub fn needs_load(&self) -> bool {
        let state = self.lock();

        !state.live.loaded && !state.live.loading
    }

    pub async fn load_tail(self: &Arc<Self>) -> Result<(), CoreError> {
        let (transport, id) = (self.pinned()?, self.chat_id()?);

        self.lock().live.loading = true;

        let result = api::blocks_before(&transport, id, PAGE_LIMIT, None).await;
        let page = self.session.guard(&transport, result);

        match page {
            Ok(page) => {
                self.install_page(page);
                self.find_prompt().await;

                Ok(())
            }
            Err(error) => {
                let mut state = self.lock();

                state.live.loading = false;
                state.live.failure = Some(error.class().to_owned());
                drop(state);
                self.changed(&[ChatChange::Header]);

                Err(error)
            }
        }
    }

    /* the prompt may precede the tail; look back */
    async fn find_prompt(self: &Arc<Self>) {
        for _ in 0..MAX_PROMPT_PAGES {
            let lost = {
                let state = self.lock();

                state.running && state.turn_text.is_none() && state.live.next_before.is_some()
            };

            if !lost || self.load_older_real().await.is_err() {
                return;
            }
        }
    }

    pub fn reload(self: &Arc<Self>) {
        if self.fence().is_err() {
            return;
        }

        {
            let mut state = self.lock();

            if state.live.loading {
                return;
            }

            state.live.loaded = false;
        }

        self.spawn(load_with_retry(Arc::downgrade(self)));
    }

    /* older pages use a cursor; restored journal restarts */
    pub async fn load_older_real(self: &Arc<Self>) -> Result<(), CoreError> {
        let (transport, id) = (self.pinned()?, self.chat_id()?);
        let Some(before) = self.lock().live.next_before else {
            return Ok(());
        };
        let result = api::blocks_before(&transport, id, PAGE_LIMIT, Some(before)).await;
        let page = self.session.guard(&transport, result)?;
        let mut state = self.lock();

        if state.live.generation != Some(page.journal_generation) {
            drop(state);
            self.reload();

            return Ok(());
        }

        state.live.next_before = page.next_before;
        state.live.blocks.upsert_batch(page.blocks);
        learn_turn(&mut state);
        reproject(&self.id, &mut state, None);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Header, ChatChange::Composer]);

        Ok(())
    }
}
