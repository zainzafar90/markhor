use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::task::JoinSet;
use zenro_contract::event::RunEndStatus;
use zenro_contract::ids::ConversationId;
use zenro_contract::warm::WarmChatsSettings;

use crate::adapter_select::Adapters;
use crate::op_error::OpError;
use crate::process::own::{ProcessIdentity, remember_process};
use crate::run::record::RunOutcome;
use crate::store::handle::Store;
use crate::warm::policy::{WarmEntries, WarmEntry, WarmFingerprint, can_reuse};
use crate::warm::store::{read_settings, write_settings};

pub struct TurnWarmth {
    pub keep_warm: bool,
    /* the parked agent this turn reuses */
    reused: Option<WarmEntry>,
}

/* the server's side of every parked agent */
pub struct WarmChats {
    pub(super) store: Store,
    pub(super) adapters: Arc<Adapters>,
    pub(super) entries: Mutex<WarmEntries>,
    settings: Arc<Mutex<WarmChatsSettings>>,
    generations: AtomicU64,
    /* shutdown: nothing parks any more */
    pub(super) closed: AtomicBool,
    pub(super) releasing: Mutex<JoinSet<()>>,
}

impl WarmChats {
    pub async fn load(store: Store, adapters: Arc<Adapters>) -> Result<Arc<Self>, OpError> {
        let settings = store.read(|conn| read_settings(conn)).await?;

        Ok(Arc::new(Self {
            store,
            adapters,
            entries: Mutex::default(),
            settings: Arc::new(Mutex::new(settings)),
            generations: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            releasing: Mutex::new(JoinSet::new()),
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

    pub(super) fn next_generation(&self) -> u64 {
        self.generations.fetch_add(1, Ordering::SeqCst)
    }

    /* memory follows commit order */
    pub async fn apply(self: &Arc<Self>, settings: WarmChatsSettings) -> Result<(), OpError> {
        let cached = self.settings.clone();

        self.store
            .write_then(
                move |tx| write_settings(tx, settings),
                move |_| *lock(&cached) = settings,
            )
            .await?;
        self.evict();

        Ok(())
    }

    /* other launch settings end the parked agent first */
    pub async fn before_turn(
        &self,
        conversation_id: ConversationId,
        fingerprint: &WarmFingerprint,
    ) -> TurnWarmth {
        let harness = fingerprint.harness();
        let taken = lock(&self.entries).remove(&conversation_id);
        let in_place = self
            .adapters
            .get(harness)
            .is_some_and(|adapter| adapter.capabilities().model_in_place);
        let reused = match taken {
            Some(entry) if can_reuse(Some(&entry), fingerprint, in_place) => Some(entry),
            Some(entry) => {
                self.stop_agent(conversation_id, entry).await;

                None
            }
            None => {
                self.release_unrecorded(conversation_id, harness).await;

                None
            }
        };

        TurnWarmth {
            keep_warm: self.settings().enabled && !self.closed.load(Ordering::SeqCst),
            reused,
        }
    }

    /* the run's record takes over the warm row */
    pub async fn started(&self, warmth: &TurnWarmth, identity: &ProcessIdentity) {
        let reused = warmth
            .reused
            .as_ref()
            .and_then(|entry| entry.process.clone());

        remember_process(&self.store, identity, reused).await;
    }

    /* the adapter may still hold the agent */
    pub async fn start_failed(&self, conversation_id: ConversationId, warmth: TurnWarmth) {
        if let Some(entry) = warmth.reused {
            self.stop_agent(conversation_id, entry).await;
        }
    }

    /* only a completed turn stays parked */
    pub async fn settle(
        self: &Arc<Self>,
        conversation_id: ConversationId,
        fingerprint: WarmFingerprint,
        identity: ProcessIdentity,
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
            true => self.park(conversation_id, fingerprint, identity).await,
            false => {
                self.release_unrecorded(conversation_id, fingerprint.harness())
                    .await
            }
        }
    }
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
