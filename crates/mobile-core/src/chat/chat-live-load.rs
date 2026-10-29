use std::sync::Arc;

use zenro_contract::ids::ConversationId;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Pinned;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_api_reads::PAGE_LIMIT;

impl ChatCtx {
    pub fn chat_id(&self) -> Result<ConversationId, CoreError> {
        conversation_id(&self.id)
    }

    pub fn pinned(&self) -> Result<Pinned, CoreError> {
        self.fence()?;

        self.session.transport()
    }

    pub fn origin(&self) -> Option<String> {
        self.session
            .lock()
            .pairing
            .as_ref()
            .map(|pairing| pairing.origin.clone())
    }

    pub async fn load_tail(self: &Arc<Self>) -> Result<(), CoreError> {
        let (transport, id) = (self.pinned()?, self.chat_id()?);

        self.lock().live.loading = true;

        let result = api::blocks_before(&transport, id, PAGE_LIMIT, None).await;
        let page = self.session.guard(&transport, result);

        match page {
            Ok(page) => {
                self.install_page(page);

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

        let weak = Arc::downgrade(self);

        self.spawn(async move {
            if let Some(ctx) = weak.upgrade()
                && let Err(error) = ctx.load_tail().await
            {
                tracing::debug!(class = error.class(), "chat reload failed");
            }
        });
    }

    /* an older page comes by cursor; a restored journal means start over */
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
        page.blocks.into_iter().for_each(|block| {
            state.live.blocks.upsert(block);
        });
        reproject(&self.id, &mut state, None);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Header]);

        Ok(())
    }
}
