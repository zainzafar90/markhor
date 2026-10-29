use std::sync::Arc;

use crate::cache::cache_outbox::Phase;
use crate::chat::chat_ctx::ChatCtx;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_api_reads::PAGE_LIMIT;

const MAX_PAGES: usize = 4;

impl ChatCtx {
    /* the record goes only after a read that began later shows the server's side */
    pub async fn discard_held(self: &Arc<Self>, id: &str) -> Result<(), CoreError> {
        let attempt = self.session.outbox.begin_discard(id)?;

        self.move_pending(id, Some(SendState::Unconfirmed), SendState::Checking);

        let held = match self.server_holds(id).await {
            Ok(held) => held,
            Err(error) => {
                self.move_pending(id, Some(SendState::Checking), SendState::Unconfirmed);

                return Err(error);
            }
        };

        if let Err(error) = self.session.outbox.remove_if(id, Phase::Held, attempt) {
            self.move_pending(id, Some(SendState::Checking), SendState::Unconfirmed);

            return Err(error);
        }

        if held {
            self.reload();
        } else {
            self.drop_pending(id);
        }

        Ok(())
    }

    /* walks the newest pages; an unfinished walk is an error, never "absent" */
    async fn server_holds(&self, id: &str) -> Result<bool, CoreError> {
        let (transport, chat) = (self.pinned()?, self.chat_id()?);
        let key = format!("cmd:{id}");
        let mut before = None;

        for _ in 0..MAX_PAGES {
            let result = api::blocks_before(&transport, chat, PAGE_LIMIT, before).await;
            let page = self.session.guard(&transport, result)?;

            self.fence()?;

            if page.blocks.iter().any(|block| block.block_id.0 == key) {
                return Ok(true);
            }

            let Some(next) = page.next_before else {
                return Ok(false);
            };

            before = Some(next);
        }

        Err(CoreError::invalid("Could not check this chat. Try again."))
    }
}
