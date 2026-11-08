use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;
use crate::preview::registry::Previews;
use crate::preview::registry_types::Entry;
use crate::preview::retire::retire;
use crate::preview::slot::SlotShared;
use crate::preview::sweep_ports::still_running;

pub const SWEEP_EVERY: Duration = Duration::from_secs(2);

struct Watched {
    index: usize,
    shared: Arc<SlotShared>,
    pid: u32,
    started: String,
}

impl Previews {
    /* no slot, no timer */
    pub(super) fn ensure_sweeper(&self) {
        if self.inner.sweeping.swap(true, Ordering::AcqRel) {
            return;
        }

        let previews = self.clone();

        tokio::spawn(async move {
            loop {
                tokio::time::sleep(SWEEP_EVERY).await;

                if !previews.sweep().await {
                    return;
                }
            }
        });
    }

    /* listeners are verified on the forward path */
    pub async fn sweep(&self) -> bool {
        let watched = self.watched().await;
        let devices = match watched.iter().any(|each| each.shared.access.has_owners()) {
            true => Some(self.known_devices().await),
            false => None,
        };

        for each in &watched {
            cut_sessions(&each.shared, devices.as_ref());
        }

        for each in &watched {
            self.sweep_one(each).await;
        }

        let table = self.inner.table.lock().await;

        if table.iter().all(Option::is_none) {
            self.inner.sweeping.store(false, Ordering::Release);

            return false;
        }

        true
    }

    async fn watched(&self) -> Vec<Watched> {
        let table = self.inner.table.lock().await;

        table
            .iter()
            .enumerate()
            .filter_map(|(index, cell)| cell.as_ref().map(|entry| watch_of(index, entry)))
            .collect()
    }

    /* known: preview-enabled; unreadable list cuts all cookies */
    async fn known_devices(&self) -> HashSet<String> {
        let data_dir = self.inner.data_dir.clone();
        let read = tokio::task::spawn_blocking(move || list_devices(&data_dir)).await;

        match read {
            Ok(Ok(devices)) => devices
                .into_iter()
                .filter(|each| each.capabilities.has(Capability::Preview))
                .map(|each| each.device_id)
                .collect(),
            Ok(Err(error)) => {
                tracing::warn!(%error, "cannot read devices; device preview cookies cut");
                HashSet::new()
            }
            Err(error) => {
                tracing::warn!(%error, "the device check stopped; device preview cookies cut");
                HashSet::new()
            }
        }
    }

    async fn sweep_one(&self, each: &Watched) {
        let shared = &each.shared;

        if shared.idle_for() >= shared.limits.idle {
            self.close_index(each.index, shared).await;

            return;
        }

        if shared.is_stopped() {
            return;
        }

        if !still_running(each.pid, &each.started).await {
            tracing::info!(slot = shared.index, "preview upstream process ended");
            shared.mark_stopped();
        }
    }

    async fn close_index(&self, index: usize, shared: &Arc<SlotShared>) {
        let mut table = self.inner.table.lock().await;
        let same = table[index]
            .as_ref()
            .is_some_and(|entry| Arc::ptr_eq(&entry.shared, shared));

        if same {
            tracing::info!(slot = shared.index, "preview slot closed after idle time");
            retire(&mut table[index]).await;
        }
    }
}

fn watch_of(index: usize, entry: &Entry) -> Watched {
    Watched {
        index,
        shared: entry.shared.clone(),
        pid: entry.pid,
        started: entry.started.clone(),
    }
}

fn cut_sessions(shared: &SlotShared, devices: Option<&HashSet<String>>) {
    shared.access.expire(Instant::now());

    if let Some(devices) = devices {
        let cut = shared.access.drop_unknown(devices);

        if cut > 0 {
            tracing::info!(slot = shared.index, cut, "revoked device cut from preview");
        }
    }
}
