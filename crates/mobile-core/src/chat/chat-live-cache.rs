use std::sync::Arc;

use markhor_contract::block::Block;

use crate::cache::cache_chats::ChatEntry;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_notifier::ChatChange;

impl ChatCtx {
    /* cached blocks paint at once, marked updating until the page lands */
    pub fn paint_cache(&self) {
        let Some(origin) = self.origin().filter(|_| self.fence().is_ok()) else {
            return;
        };

        match self.session.chat_cache.load(&origin, &self.id) {
            Ok(Some(entry)) => {
                let mut state = self.lock();

                entry.blocks.into_iter().for_each(|block| {
                    state.live.blocks.upsert(block);
                });
                state.live.seq = entry.seq;
                state.live.generation = Some(entry.journal_generation);
                state.live.next_before = entry.next_before;
                reproject(&self.id, &mut state, None);
                drop(state);
                self.changed(&[ChatChange::Rows, ChatChange::Header]);
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(class = error.class(), "could not read the chat cache"),
        }
    }

    /* identity and cache epoch are read together, before the snapshot */
    fn cache_identity(&self) -> Option<(String, u64)> {
        let state = self.session.lock();

        if state.pairing_gen != self.epoch {
            return None;
        }

        Some((state.pairing.as_ref()?.origin.clone(), state.epoch))
    }

    pub fn save_cache(&self) {
        let Some((origin, epoch)) = self.cache_identity() else {
            return;
        };
        let state = self.lock();
        let blocks: Vec<Block> = state.live.blocks.ordered().cloned().collect();
        let entry = ChatEntry {
            conversation_id: self.id.clone(),
            journal_generation: state.live.generation.unwrap_or(0),
            seq: state.live.seq,
            next_before: state.live.next_before,
            blocks,
        };

        drop(state);

        let session = Arc::clone(&self.session);

        self.session.handle.spawn_blocking(move || {
            if let Err(error) = session.chat_cache.save(epoch, &origin, entry) {
                tracing::warn!(class = error.class(), "could not write the chat cache");
            }
        });
    }
}
