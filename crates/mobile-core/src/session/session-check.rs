use std::collections::HashSet;
use std::sync::Arc;

use crate::cache::cache_alerts;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_inbox::AttentionAlert;
use crate::inbox::inbox_alerts::attention_alerts;
use crate::session::session_clock::now_ms;
use crate::session::session_core::Session;

impl Session {
    /* one list read; the chats that need you or failed since the last look */
    pub async fn check_attention(self: &Arc<Self>) -> Result<Vec<AttentionAlert>, CoreError> {
        self.ensure_transport()?;
        self.refresh_list().await?;

        let (chats, origin) = self.chats_and_origin();
        let seen = self.seen_alerts(origin.as_deref());
        let (alerts, keys) = attention_alerts(&chats, &seen, now_ms());

        self.store_alerts(origin.as_deref(), &keys);

        Ok(alerts)
    }

    /* what is on screen as the app leaves counts as told */
    pub fn remember_attention(&self) {
        let (chats, origin) = self.chats_and_origin();
        let (_, keys) = attention_alerts(&chats, &HashSet::new(), now_ms());

        self.store_alerts(origin.as_deref(), &keys);
    }

    fn ensure_transport(self: &Arc<Self>) -> Result<(), CoreError> {
        if self.lock().transport.is_some() {
            return Ok(());
        }

        self.settle_owed_wipe()?;

        let pairing = self.load_pairing()?.ok_or(CoreError::Unpaired)?;

        self.attach(pairing).map(|_| ()).ok_or(CoreError::Unpaired)
    }

    fn chats_and_origin(
        &self,
    ) -> (
        Vec<zenro_contract::block::ConversationSummary>,
        Option<String>,
    ) {
        let state = self.lock();

        (
            state.chats.clone(),
            state.pairing.as_ref().map(|each| each.origin.clone()),
        )
    }

    fn seen_alerts(&self, origin: Option<&str>) -> HashSet<String> {
        let dir = &self.options.cache_dir;

        match origin {
            Some(origin) if !dir.is_empty() => {
                cache_alerts::load(dir, origin).unwrap_or_else(|error| {
                    tracing::warn!(class = error.class(), "could not read the told list");

                    HashSet::new()
                })
            }
            _ => HashSet::new(),
        }
    }

    fn store_alerts(&self, origin: Option<&str>, keys: &HashSet<String>) {
        let dir = &self.options.cache_dir;

        if let (false, Some(origin)) = (dir.is_empty(), origin)
            && let Err(error) = cache_alerts::save(dir, origin, keys)
        {
            tracing::warn!(class = error.class(), "could not save the told list");
        }
    }
}

#[cfg(test)]
#[path = "session-check-tests.rs"]
mod tests;
