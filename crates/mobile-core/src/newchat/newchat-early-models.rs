use std::sync::Arc;
use std::time::Duration;

use crate::cache::cache_models;
use crate::session::session_core::Session;
use crate::wire::wire_api_chat as chat_api;

/* the server keeps its list this long */
const FRESH_FOR: Duration = Duration::from_secs(600);

impl Session {
    /* quiet by design; menus still fetch when opened */
    pub(crate) fn fetch_models_early(self: &Arc<Self>, epoch: u64) {
        if self.demo || cache_models::is_fresh(&self.options.cache_dir, FRESH_FOR) {
            return;
        }

        let session = Arc::clone(self);

        self.handle
            .spawn(async move { session.save_all_models(epoch).await });
    }

    async fn save_all_models(&self, epoch: u64) {
        let Ok(transport) = self.transport() else {
            return;
        };
        let reply = chat_api::all_models(&transport).await;

        if transport.epoch != epoch || !self.generation_is(epoch) {
            return;
        }

        let saved = match reply {
            Ok(reply) => cache_models::save_all(&self.options.cache_dir, &reply),
            Err(failure) => {
                tracing::debug!(class = failure.class(), "early model fetch failed");

                return;
            }
        };

        if let Err(error) = saved {
            tracing::warn!(class = error.class(), "could not save the model lists");
        }
    }
}

#[cfg(test)]
#[path = "newchat-early-models-tests.rs"]
mod tests;
