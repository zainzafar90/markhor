use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::watch;

use crate::project_search::index_build::{BuildFailed, build};
use crate::project_search::index_entry::Index;
use crate::project_search::index_state::{Live, Slot, State};
use crate::sync::poison_lock::lock;

const REAP_EVERY: Duration = Duration::from_secs(30);

pub enum Lookup {
    Ready(Arc<Index>),
    Building(watch::Receiver<bool>),
    Unavailable,
}

/* one index per folder; clones share the set */
#[derive(Clone, Default)]
pub struct IndexStore {
    state: Arc<Mutex<State>>,
}

impl IndexStore {
    fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

    /* starts the build on first use */
    pub fn lookup(&self, root: &Path) -> Lookup {
        let now = Instant::now();
        let mut state = self.state();

        state.evict_idle(now);

        if let Some(live) = state.touch(root, now) {
            return match &live.slot {
                Slot::Ready(index) => Lookup::Ready(index.clone()),
                Slot::Building(done) => Lookup::Building(done.clone()),
                Slot::Failed => Lookup::Unavailable,
            };
        }

        if !state.make_room() {
            return Lookup::Unavailable;
        }

        let (finished, done) = watch::channel(false);

        state.live.insert(
            root.to_path_buf(),
            Live::new(Slot::Building(done.clone()), now),
        );
        self.ensure_reaper(&mut state);
        drop(state);

        let store = self.clone();
        let root = root.to_path_buf();

        tokio::spawn(async move {
            let built = build(&root, None).await;

            store.finish(&root, built);

            /* no waiter left is fine */
            let _ = finished.send(true);
        });

        Lookup::Building(done)
    }

    fn finish(&self, root: &Path, built: Result<Index, BuildFailed>) {
        let mut state = self.state();
        let Some(live) = state.live.get_mut(root) else {
            return;
        };

        match built {
            Ok(index) => {
                tracing::info!(
                    root = %root.display(),
                    files = index.entries.len(),
                    bytes = index.bytes,
                    uncached = index.uncached,
                    millis = index.cost.as_millis() as u64,
                    "project search index built"
                );

                live.slot = Slot::Ready(Arc::new(index));
            }
            Err(error) => {
                tracing::warn!(root = %root.display(), %error, "project search index failed");

                live.slot = Slot::Failed;
                live.since = Instant::now();
            }
        }
    }

    /* old index returned on failure; failure is logged */
    pub async fn refresh(&self, root: &Path, old: Arc<Index>) -> Arc<Index> {
        let rebuilt = build(root, Some(old.clone())).await;
        let mut state = self.state();
        let live = state.live.get_mut(root);

        match (rebuilt, live) {
            (Ok(index), Some(live)) => {
                let index = Arc::new(index);

                live.slot = Slot::Ready(index.clone());
                live.refreshing = false;

                index
            }
            (Ok(index), None) => Arc::new(index),
            (Err(error), live) => {
                tracing::warn!(root = %root.display(), %error, "project search refresh failed");

                if let Some(live) = live {
                    live.refreshing = false;
                }

                old
            }
        }
    }

    /* one background refresh per folder at a time */
    pub fn refresh_later(&self, root: &Path, old: Arc<Index>) {
        let mut state = self.state();
        let Some(live) = state.live.get_mut(root) else {
            return;
        };

        if live.refreshing {
            return;
        }

        live.refreshing = true;
        drop(state);

        let store = self.clone();
        let root = root.to_path_buf();

        tokio::spawn(async move {
            store.refresh(&root, old).await;
        });
    }

    /* run end; unsearched folders stay unbuilt */
    pub fn refresh_known(&self, root: &Path) {
        let ready = match self.state().live.get(root).map(|live| &live.slot) {
            Some(Slot::Ready(index)) => Some(index.clone()),
            _ => None,
        };

        if let Some(index) = ready {
            self.refresh_later(root, index);
        }
    }

    /* the timer exists only while some index does */
    fn ensure_reaper(&self, state: &mut State) {
        if state.reaping {
            return;
        }

        state.reaping = true;

        let store = self.clone();

        tokio::spawn(async move {
            loop {
                tokio::time::sleep(REAP_EVERY).await;

                let mut state = store.state();

                state.evict_idle(Instant::now());

                if state.live.is_empty() {
                    state.reaping = false;

                    return;
                }
            }
        });
    }
}

#[cfg(test)]
#[path = "project-search-index-store-tests.rs"]
mod tests;
