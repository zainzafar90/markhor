use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::access::device_store::list_devices;
use crate::preview::registry::{Previews, retire};
use crate::preview::registry_types::Entry;
use crate::preview::slot::SlotShared;
use crate::process::marker::read_start_marker;

/* a revoked device loses its cookie within this */
pub const SWEEP_EVERY: Duration = Duration::from_secs(2);

struct Watched {
    index: usize,
    shared: Arc<SlotShared>,
    pid: u32,
    started: String,
}

impl Previews {
    /* runs only while a slot exists; no slot, no timer */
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

    /* false once no slot is left, and the sweeper has ended */
    pub async fn sweep(&self) -> bool {
        let watched = self.watched().await;
        let devices = self.known_devices().await;

        for each in &watched {
            self.sweep_one(each, devices.as_ref()).await;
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

    /* None when the list cannot be read: nobody is cut on a guess */
    async fn known_devices(&self) -> Option<HashSet<String>> {
        let data_dir = self.inner.data_dir.clone();
        let read = tokio::task::spawn_blocking(move || list_devices(&data_dir)).await;

        match read {
            Ok(Ok(devices)) => Some(devices.into_iter().map(|each| each.device_id).collect()),
            Ok(Err(error)) => {
                tracing::warn!(%error, "cannot read devices; preview cookies not rechecked");
                None
            }
            Err(error) => {
                tracing::warn!(%error, "the device check stopped");
                None
            }
        }
    }

    async fn sweep_one(&self, each: &Watched, devices: Option<&HashSet<String>>) {
        let shared = &each.shared;

        if shared.idle_for() >= shared.limits.idle {
            self.close_index(each.index, shared).await;

            return;
        }

        if !shared.is_stopped() && !still_running(each.pid, &each.started).await {
            tracing::info!(slot = shared.index, "preview upstream process ended");
            shared.mark_stopped();
        }

        if let Some(devices) = devices {
            cut_revoked(shared, devices);
        }
    }

    async fn close_index(&self, index: usize, shared: &Arc<SlotShared>) {
        let mut table = self.inner.table.lock().await;
        let same = table[index]
            .as_ref()
            .is_some_and(|entry| Arc::ptr_eq(&entry.shared, shared));

        if same {
            tracing::info!(slot = shared.index, "preview slot closed after idle time");
            retire(table[index].take());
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

fn cut_revoked(shared: &SlotShared, devices: &HashSet<String>) {
    let owners = match shared.access.owners() {
        Ok(owners) => owners,
        Err(error) => {
            tracing::error!(slot = shared.index, ?error, "cannot list preview sign-ins");

            return;
        }
    };

    for owner in owners.iter().filter(|owner| !devices.contains(*owner)) {
        match shared.access.drop_owner(owner) {
            Ok(cut) => tracing::info!(slot = shared.index, cut, "revoked device cut from preview"),
            Err(error) => {
                tracing::error!(slot = shared.index, ?error, "cannot cut a revoked device")
            }
        }
    }
}

/* the same process, not a new one on the old pid */
async fn still_running(pid: u32, started: &str) -> bool {
    let read = tokio::task::spawn_blocking(move || read_start_marker(pid)).await;

    match read {
        Ok(Ok(Some(marker))) => marker == started,
        Ok(Ok(None)) => false,
        Ok(Err(error)) => {
            tracing::warn!(%error, "cannot check the preview process; treating it as ended");
            false
        }
        Err(error) => {
            tracing::warn!(%error, "the process check stopped; treating it as ended");
            false
        }
    }
}
