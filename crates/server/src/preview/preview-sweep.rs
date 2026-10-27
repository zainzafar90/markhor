use std::collections::HashSet;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crate::access::device_store::list_devices;
use crate::preview::registry::{Previews, retire};
use crate::preview::registry_types::Entry;
use crate::preview::scan_parse::SocketRow;
use crate::preview::slot::SlotShared;
use crate::preview::sweep_ports::{holds, listening_of};
use crate::process::marker::read_start_marker;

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

    pub async fn sweep(&self) -> bool {
        self.sweep_with(|pids| async move { listening_of(&pids).await })
            .await
    }

    /* sessions are cut first, so a slow listener read never delays a revocation */
    pub(super) async fn sweep_with<F, Fut>(&self, read: F) -> bool
    where
        F: FnOnce(Vec<u32>) -> Fut,
        Fut: Future<Output = Option<Vec<SocketRow>>>,
    {
        let watched = self.watched().await;
        let devices = match watched.iter().any(|each| each.shared.access.has_owners()) {
            true => self.known_devices().await,
            false => None,
        };

        for each in &watched {
            cut_sessions(&each.shared, devices.as_ref());
        }

        let running: Vec<u32> = watched
            .iter()
            .filter(|each| !each.shared.is_stopped())
            .map(|each| each.pid)
            .collect();
        let listening = match running.is_empty() {
            true => None,
            false => read(running).await,
        };

        for each in &watched {
            self.sweep_one(each, listening.as_deref()).await;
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

    /* an unreadable list cuts nobody */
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

    async fn sweep_one(&self, each: &Watched, listening: Option<&[SocketRow]>) {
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

            return;
        }

        match listening {
            Some(rows) if holds(rows, each.pid, shared.upstream) => shared.set_unverified(false),
            Some(_) => {
                tracing::info!(
                    slot = shared.index,
                    "preview upstream process lost its port"
                );
                shared.mark_stopped();
            }
            None => shared.set_unverified(true),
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

fn cut_sessions(shared: &SlotShared, devices: Option<&HashSet<String>>) {
    shared.access.expire(Instant::now());

    if let Some(devices) = devices {
        let cut = shared.access.drop_unknown(devices);

        if cut > 0 {
            tracing::info!(slot = shared.index, cut, "revoked device cut from preview");
        }
    }
}

/* a reused pid is not the same process */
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
