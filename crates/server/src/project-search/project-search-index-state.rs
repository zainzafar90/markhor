use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::watch;

use crate::project_search::index_entry::{INDEX_BYTES, Index};

/* an unused index frees its memory; a VPS cannot hold many large ones */
pub const IDLE_EVICT: Duration = Duration::from_secs(10 * 60);
pub const MAX_LIVE: usize = 4;
pub const TOTAL_BYTES: usize = 2 * INDEX_BYTES;
pub const FAILED_FOR: Duration = Duration::from_secs(5 * 60);

pub enum Slot {
    Building(watch::Receiver<bool>),
    Ready(Arc<Index>),
    Failed,
}

pub struct Live {
    pub slot: Slot,
    pub used: Instant,
    pub since: Instant,
    pub refreshing: bool,
}

impl Live {
    pub fn new(slot: Slot, now: Instant) -> Self {
        Self {
            slot,
            used: now,
            since: now,
            refreshing: false,
        }
    }
}

#[derive(Default)]
pub struct State {
    pub live: HashMap<PathBuf, Live>,
    pub reaping: bool,
}

impl State {
    pub fn touch(&mut self, root: &Path, now: Instant) -> Option<&mut Live> {
        let live = self.live.get_mut(root)?;

        live.used = now;

        Some(live)
    }

    /* memory held or promised: a build may fill its whole budget */
    pub fn reserved(&self) -> usize {
        self.live
            .values()
            .map(|live| match &live.slot {
                Slot::Ready(index) => index.bytes,
                Slot::Building(_) => INDEX_BYTES,
                Slot::Failed => 0,
            })
            .sum()
    }

    /* drops least recently used until one more full index fits; false if builds block it */
    pub fn make_room(&mut self) -> bool {
        loop {
            if self.live.len() < MAX_LIVE && self.reserved() + INDEX_BYTES <= TOTAL_BYTES {
                return true;
            }

            let victim = self
                .live
                .iter()
                .filter(|(_, live)| !matches!(live.slot, Slot::Building(_)))
                .min_by_key(|(_, live)| live.used)
                .map(|(root, _)| root.clone());

            let Some(victim) = victim else {
                return false;
            };

            self.live.remove(&victim);
        }
    }

    pub fn evict_idle(&mut self, now: Instant) {
        self.live.retain(|_, live| match live.slot {
            Slot::Building(_) => true,
            Slot::Failed => now.saturating_duration_since(live.since) < FAILED_FOR,
            Slot::Ready(_) => now.saturating_duration_since(live.used) < IDLE_EVICT,
        });
    }
}

#[cfg(test)]
#[path = "project-search-index-state-tests.rs"]
mod tests;
