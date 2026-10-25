use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use zenro_contract::event::RunEndStatus;
use zenro_contract::harness::Harness;
use zenro_contract::ids::ConversationId;
use zenro_contract::warm::WarmChatsSettings;

use crate::adapter_select::Adapters;
use crate::op_error::OpError;
use crate::process::record::OwnedProcess;
use crate::run::record::RunOutcome;
use crate::store::handle::Store;
use crate::warm::policy::{WarmEntries, WarmEntry, WarmFingerprint, can_reuse, over_cap};
use crate::warm::store::{WarmProcess, forget_warm, read_settings, record_warm, write_settings};

pub struct TurnWarmth {
    pub keep_warm: bool,
    reusing: bool,
}

/* the server's side of every parked agent */
pub struct WarmChats {
    store: Store,
    pub(super) adapters: Arc<Adapters>,
    pub(super) entries: Mutex<WarmEntries>,
    settings: Mutex<WarmChatsSettings>,
}

impl WarmChats {
    pub async fn load(store: Store, adapters: Arc<Adapters>) -> Result<Arc<Self>, OpError> {
        let settings = store.read(|conn| read_settings(conn)).await?;

        Ok(Arc::new(Self {
            store,
            adapters,
            entries: Mutex::default(),
            settings: Mutex::new(settings),
        }))
    }

    pub fn settings(&self) -> WarmChatsSettings {
        *lock(&self.settings)
    }

    pub fn warm_ids(&self) -> Vec<ConversationId> {
        let mut ids: Vec<ConversationId> = lock(&self.entries).keys().copied().collect();

        ids.sort();

        ids
    }

    /* other settings end the parked agent first */
    pub async fn before_turn(
        &self,
        conversation_id: ConversationId,
        fingerprint: &WarmFingerprint,
    ) -> TurnWarmth {
        let taken = lock(&self.entries).remove(&conversation_id);
        let reusing = can_reuse(taken.as_ref(), fingerprint);

        match taken {
            _ if reusing => {}
            Some(entry) => {
                self.end_agent(conversation_id, entry.fingerprint.harness())
                    .await
            }
            None => self.release_unrecorded(conversation_id, fingerprint.harness()),
        }

        TurnWarmth {
            keep_warm: self.settings().enabled,
            reusing,
        }
    }

    /* after the run recorded the reused process */
    pub async fn started(&self, conversation_id: ConversationId, warmth: &TurnWarmth) {
        if warmth.reusing {
            self.forget(conversation_id).await;
        }
    }

    /* only a completed turn stays parked */
    pub async fn settle(
        &self,
        conversation_id: ConversationId,
        fingerprint: WarmFingerprint,
        owned: Option<OwnedProcess>,
        outcome: &RunOutcome,
    ) {
        let completed = matches!(
            outcome,
            RunOutcome::Ended {
                status: RunEndStatus::Completed,
                ..
            }
        );

        match completed {
            true => self.park(conversation_id, fingerprint, owned).await,
            false => self.release_unrecorded(conversation_id, fingerprint.harness()),
        }
    }

    async fn park(
        &self,
        conversation_id: ConversationId,
        fingerprint: WarmFingerprint,
        owned: Option<OwnedProcess>,
    ) {
        if let Some(owned) = owned {
            let process = WarmProcess {
                conversation_id,
                process_group: owned.process_group,
                start_marker: owned.start_marker,
            };

            if let Err(error) = self.store.write(move |tx| record_warm(tx, &process)).await {
                tracing::error!(%conversation_id, %error, "parked agent unrecorded; a crash leaks it");
            }
        }

        let entry = WarmEntry {
            fingerprint,
            parked_at: Instant::now(),
        };

        lock(&self.entries).insert(conversation_id, entry);
        tracing::info!(%conversation_id, "agent parked warm");
        self.evict().await;
    }

    pub async fn release(&self, conversation_id: ConversationId) {
        let taken = lock(&self.entries).remove(&conversation_id);

        if let Some(entry) = taken {
            self.end_agent(conversation_id, entry.fingerprint.harness())
                .await;
        }
    }

    pub async fn apply(&self, settings: WarmChatsSettings) -> Result<(), OpError> {
        self.store
            .write(move |tx| write_settings(tx, settings))
            .await?;
        *lock(&self.settings) = settings;
        self.evict().await;

        Ok(())
    }

    async fn evict(&self) {
        let over = over_cap(&lock(&self.entries), self.settings());

        for conversation_id in over {
            tracing::info!(%conversation_id, "warm cap reached; ending the oldest");
            self.release(conversation_id).await;
        }
    }

    /* parked by the adapter, never recorded here */
    pub fn release_unrecorded(&self, conversation_id: ConversationId, harness: Harness) {
        if let Some(adapter) = self.adapters.get(harness) {
            adapter.release_warm(conversation_id);
        }
    }

    async fn end_agent(&self, conversation_id: ConversationId, harness: Harness) {
        self.release_unrecorded(conversation_id, harness);
        self.forget(conversation_id).await;
    }

    async fn forget(&self, conversation_id: ConversationId) {
        let forgotten = self
            .store
            .write(move |tx| forget_warm(tx, conversation_id))
            .await;

        if let Err(error) = forgotten {
            tracing::error!(%conversation_id, %error, "stale warm row left for boot cleanup");
        }
    }
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
