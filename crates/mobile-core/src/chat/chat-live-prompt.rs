use std::sync::Arc;

use markhor_contract::block::BlockKind;
use markhor_contract::ids::CommandId;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::wire::wire_api_chat as api;

const MAX_PROMPT_PAGES: usize = 4;

impl ChatCtx {
    /* the prompt may precede the tail; ask for it by id */
    pub(crate) async fn find_prompt(self: &Arc<Self>) {
        let command = {
            let state = self.lock();

            if !(state.running && state.turn_text.is_none()) {
                return;
            }

            state.live.prompt_command
        };

        match command {
            Some(command) => self.fetch_prompt(command).await,
            None => self.page_back_for_prompt().await,
        }
    }

    async fn fetch_prompt(self: &Arc<Self>, command: CommandId) {
        let (Ok(transport), Ok(id)) = (self.pinned(), self.chat_id()) else {
            return;
        };
        let result = api::prompt_block(&transport, id, command).await;

        match self.session.guard(&transport, result) {
            Ok(block) => {
                let BlockKind::UserText { text, .. } = block.kind else {
                    return;
                };

                self.lock().turn_text.get_or_insert(text);
                self.changed(&[ChatChange::Header, ChatChange::Composer]);
            }
            Err(error) => {
                tracing::debug!(class = error.class(), "prompt lookup failed");
            }
        }
    }

    /* servers without the command id: bounded page walk */
    async fn page_back_for_prompt(self: &Arc<Self>) {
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
}
