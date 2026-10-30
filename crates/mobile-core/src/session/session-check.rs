use std::collections::HashSet;
use std::sync::Arc;

use markhor_contract::block::ConversationSummary;

use crate::cache::cache_alerts;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_inbox::AttentionAlert;
use crate::inbox::inbox_alerts::attention_alerts;
use crate::session::session_clock::now_ms;
use crate::session::session_core::{Pinned, Session, stale_pairing};
use crate::session::session_restore::{Restored, Restoring};
use crate::wire::wire_api_reads as api;

impl Session {
    /* one list request; nothing but the told file is written */
    pub async fn check_attention(self: &Arc<Self>) -> Result<Vec<AttentionAlert>, CoreError> {
        self.ensure_transport()?;

        let transport = self.transport()?;
        let list = self.guard(&transport, api::conversations(&transport).await)?;
        let id = self.pairing_id_of(&transport)?;

        self.settle_check(&transport, &id, &list.conversations)
    }

    /* the platform accepted these; false: the pairing changed, take them back */
    pub fn confirm_told(&self, pairing_id: &str, keys: &[String]) -> bool {
        let _pairing = self.pairing_lock();

        if !self.pairing_is_current(pairing_id) {
            return false;
        }

        let mut told = self.told(pairing_id).unwrap_or_default();

        told.extend(keys.iter().cloned());
        self.store_told(pairing_id, &told);

        true
    }

    /* what is on screen as the app leaves counts as told; only from a loaded list */
    pub fn remember_attention(&self) {
        let (chats, id, loaded) = {
            let state = self.lock();
            let id = state.pairing.as_ref().map(|each| each.pairing_id.clone());

            (state.chats.clone(), id, state.list_loaded)
        };

        let Some(id) = id.filter(|_| loaded) else {
            return;
        };
        let _pairing = self.pairing_lock();

        if !self.pairing_is_current(&id) {
            return;
        }

        let (_, keys) = attention_alerts(&chats, &HashSet::new(), now_ms(), &id);
        let mut told = self.told(&id).unwrap_or_default();

        told.extend(keys);
        self.store_told(&id, &told);
    }

    fn settle_check(
        &self,
        transport: &Pinned,
        id: &str,
        chats: &[ConversationSummary],
    ) -> Result<Vec<AttentionAlert>, CoreError> {
        let _pairing = self.pairing_lock();

        if !self.is_current(transport) || !self.pairing_is_current(id) {
            return Err(stale_pairing());
        }

        let Some(seen) = self.told(id) else {
            let (_, keys) = attention_alerts(chats, &HashSet::new(), now_ms(), id);

            self.store_told(id, &keys);

            return Ok(Vec::new());
        };
        let (alerts, keys) = attention_alerts(chats, &seen, now_ms(), id);
        let kept: HashSet<String> = seen.intersection(&keys).cloned().collect();

        if kept != seen {
            self.store_told(id, &kept);
        }

        Ok(alerts)
    }

    fn ensure_transport(self: &Arc<Self>) -> Result<(), CoreError> {
        if self.lock().transport.is_some() {
            return Ok(());
        }

        match self.restore() {
            Ok(Restored::Attached { .. }) => Ok(()),
            Ok(Restored::Unpaired | Restored::Refused) => Err(CoreError::Unpaired),
            Err(Restoring::Owed(error) | Restoring::Unreadable(error)) => Err(error),
        }
    }

    fn pairing_id_of(&self, transport: &Pinned) -> Result<String, CoreError> {
        let state = self.lock();

        if state.epoch != transport.epoch {
            return Err(stale_pairing());
        }

        state
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone())
            .ok_or(CoreError::Unpaired)
    }

    /* none: nothing recorded yet; no store at all (demo) tells everything */
    fn told(&self, id: &str) -> Option<HashSet<String>> {
        let dir = &self.options.cache_dir;

        if dir.is_empty() {
            return Some(HashSet::new());
        }

        cache_alerts::load(dir, id).unwrap_or_else(|error| {
            tracing::warn!(class = error.class(), "could not read the told list");

            None
        })
    }

    fn store_told(&self, id: &str, keys: &HashSet<String>) {
        let dir = &self.options.cache_dir;

        if !dir.is_empty()
            && let Err(error) = cache_alerts::save(dir, id, keys)
        {
            tracing::warn!(class = error.class(), "could not save the told list");
        }
    }
}

#[cfg(test)]
#[path = "session-check-tests.rs"]
mod tests;
