use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_contract::ids::ConversationId;
use tokio::sync::watch;

use crate::background::poll::poll_background_tasks;
use crate::sync::poison_lock::lock;
use crate::warm::chats::WarmChats;
use crate::warm::policy::{Victim, idle_past};

const REAP_EVERY: Duration = Duration::from_secs(30);

pub async fn reap_warm_chats(warm: Arc<WarmChats>, mut shutdown: watch::Receiver<bool>) {
    loop {
        if *shutdown.borrow() {
            return;
        }

        tokio::select! {
            () = tokio::time::sleep(REAP_EVERY) => warm.reap(Instant::now()).await,
            _ = shutdown.changed() => {}
        }
    }
}

impl WarmChats {
    /* idle timeout, dead agents, then the cap */
    pub async fn reap(self: &Arc<Self>, now: Instant) {
        for (conversation_id, generation) in idle_past(&self.candidates(), now) {
            tracing::info!(%conversation_id, "warm agent idle; ending it");
            self.release(conversation_id, Some(generation)).await;
        }

        let checked_at = Instant::now();
        let live: HashSet<ConversationId> = self
            .adapters
            .harnesses()
            .into_iter()
            .filter_map(|harness| self.adapters.get(harness))
            .flat_map(|adapter| adapter.warm_chats())
            .collect();
        let dead: Vec<Victim> = lock(&self.entries)
            .iter()
            .filter(|(id, entry)| entry.parked_at < checked_at && !live.contains(id))
            .map(|(id, entry)| (*id, entry.generation))
            .collect();

        for (conversation_id, generation) in dead {
            tracing::warn!(%conversation_id, "warm agent exited while parked");
            self.release(conversation_id, Some(generation)).await;
        }

        self.evict();
        poll_background_tasks(&self.store, &self.adapters).await;
    }
}

#[cfg(test)]
#[path = "warm-reaper-tests.rs"]
pub(super) mod tests;
