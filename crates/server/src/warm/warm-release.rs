use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::warm::{WarmRelease, released};

use crate::background::poll::forget_background_tasks;
use crate::store::handle::Store;
use crate::sync::poison_lock::lock;
use crate::warm::chats::WarmChats;
use crate::warm::policy::WarmEntry;
use crate::warm::store::{WarmProcess, forget_warm};

impl WarmChats {
    /* Some: only that parked generation */
    pub async fn release(&self, conversation_id: ConversationId, generation: Option<u64>) {
        if let Some(entry) = self.take_entry(conversation_id, generation) {
            self.stop_agent(conversation_id, entry).await;
        }
    }

    fn take_entry(
        &self,
        conversation_id: ConversationId,
        generation: Option<u64>,
    ) -> Option<WarmEntry> {
        let mut entries = lock(&self.entries);
        let ours = entries.get(&conversation_id).is_some_and(|entry| {
            generation.is_none_or(|generation| generation == entry.generation)
        });

        match ours {
            true => entries.remove(&conversation_id),
            false => None,
        }
    }

    pub(super) async fn stop_agent(&self, conversation_id: ConversationId, entry: WarmEntry) {
        self.mcp.revoke_parked(conversation_id);

        let lost = self.wakeup_pending(conversation_id);
        let stopping = self.adapter_release(conversation_id, entry.fingerprint.harness());

        if lost {
            self.note_lost_wakeup(conversation_id).await;
        }

        settle_stop(self.store.clone(), conversation_id, entry.process, stopping).await;
    }

    /* the adapter's slot empties before this returns */
    pub(super) fn release_behind(
        self: &Arc<Self>,
        conversation_id: ConversationId,
        generation: u64,
    ) {
        let Some(entry) = self.take_entry(conversation_id, Some(generation)) else {
            return;
        };

        self.mcp.revoke_parked(conversation_id);

        let lost = self.wakeup_pending(conversation_id);
        let stopping = self.adapter_release(conversation_id, entry.fingerprint.harness());
        let settling = settle_stop(self.store.clone(), conversation_id, entry.process, stopping);
        let chats = Arc::clone(self);
        let stop = async move {
            if lost {
                chats.note_lost_wakeup(conversation_id).await;
            }

            settling.await;
        };
        let mut releasing = lock(&self.releasing);

        while releasing.try_join_next().is_some() {}

        releasing.spawn(stop);
    }

    /* parked by the adapter, never recorded here */
    pub async fn release_unrecorded(&self, conversation_id: ConversationId, harness: Harness) {
        self.mcp.revoke_parked(conversation_id);

        if let Err(error) = self.adapter_release(conversation_id, harness).await {
            tracing::error!(%conversation_id, %error, "unrecorded warm agent may still run");
        }
    }

    /* updater is about to replace agent's binary */
    pub async fn release_harness(&self, harness: Harness) {
        let parked: Vec<(ConversationId, WarmEntry)> = {
            let mut entries = lock(&self.entries);
            let ours: Vec<ConversationId> = entries
                .iter()
                .filter(|(_, entry)| entry.fingerprint.harness() == harness)
                .map(|(id, _)| *id)
                .collect();

            ours.into_iter()
                .filter_map(|id| entries.remove(&id).map(|entry| (id, entry)))
                .collect()
        };
        let stops = parked
            .into_iter()
            .map(|(conversation_id, entry)| self.stop_agent(conversation_id, entry));

        futures::future::join_all(stops).await;
    }

    /* signed-out or removed: parked agents hold old login */
    pub async fn release_config_dir(&self, dir: &Path) {
        let parked: Vec<(ConversationId, WarmEntry)> = {
            let mut entries = lock(&self.entries);
            let ours: Vec<ConversationId> = entries
                .iter()
                .filter(|(_, entry)| entry.fingerprint.config_dir() == Some(dir))
                .map(|(id, _)| *id)
                .collect();

            ours.into_iter()
                .filter_map(|id| entries.remove(&id).map(|entry| (id, entry)))
                .collect()
        };
        let stops = parked
            .into_iter()
            .map(|(conversation_id, entry)| self.stop_agent(conversation_id, entry));

        futures::future::join_all(stops).await;
    }

    fn adapter_release(&self, conversation_id: ConversationId, harness: Harness) -> WarmRelease {
        forget_background_tasks(&self.store, &self.adapters, conversation_id, harness);

        match self.adapters.get(harness) {
            Some(adapter) => adapter.release_warm(conversation_id),
            None => released(),
        }
    }

    /* shutdown step 1: nothing parks after this */
    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }

    /* shutdown step 2: every parked agent, every stop */
    pub async fn drain(&self) {
        self.close();

        let parked: Vec<(ConversationId, WarmEntry)> = lock(&self.entries).drain().collect();
        let stops = parked
            .into_iter()
            .map(|(conversation_id, entry)| self.stop_agent(conversation_id, entry));

        futures::future::join_all(stops).await;

        let mut releasing = std::mem::take(&mut *lock(&self.releasing));

        while releasing.join_next().await.is_some() {}
    }
}

/* a failed stop keeps the row for boot */
async fn settle_stop(
    store: Store,
    conversation_id: ConversationId,
    process: Option<WarmProcess>,
    stopping: WarmRelease,
) {
    if let Err(error) = stopping.await {
        tracing::error!(%conversation_id, %error, "warm agent may live; boot will stop it");

        return;
    }

    let Some(process) = process else {
        return;
    };

    if let Err(error) = store.write(move |tx| forget_warm(tx, &process)).await {
        tracing::error!(%conversation_id, %error, "stale warm row left for boot cleanup");
    }
}
