use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::watch;
use zenro_contract::ids::ConversationId;

use crate::warm::chats::{WarmChats, lock};
use crate::warm::policy::{IDLE_TIMEOUT, idle_past};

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
    /* idle timeout, then agents that died parked */
    pub async fn reap(&self, now: Instant) {
        let expired = idle_past(&lock(&self.entries), now, IDLE_TIMEOUT);

        for conversation_id in expired {
            tracing::info!(%conversation_id, "warm agent idle; ending it");
            self.release(conversation_id).await;
        }

        let checked_at = Instant::now();
        let live: HashSet<ConversationId> = self
            .adapters
            .harnesses()
            .into_iter()
            .filter_map(|harness| self.adapters.get(harness))
            .flat_map(|adapter| adapter.warm_chats())
            .collect();
        let dead: Vec<ConversationId> = lock(&self.entries)
            .iter()
            .filter(|(id, entry)| entry.parked_at < checked_at && !live.contains(id))
            .map(|(id, _)| *id)
            .collect();

        for conversation_id in dead {
            tracing::warn!(%conversation_id, "warm agent exited while parked");
            self.release(conversation_id).await;
        }
    }
}

#[cfg(test)]
#[path = "warm-reaper-tests.rs"]
mod tests;
