use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use zenro_contract::agent_cli::AgentCliView;
use zenro_contract::harness::Harness;

use crate::agent_cli::spec::{CliSpec, MANAGED};
use crate::sync::poison_lock::lock;

pub const TTL: Duration = Duration::from_secs(10 * 60);

struct Entry {
    at: Instant,
    view: AgentCliView,
}

/* probes run on demand only: no timer refreshes this */
#[derive(Default)]
pub struct ProbeCache {
    entries: Mutex<HashMap<Harness, Entry>>,
    /* one probe round at a time, so a second page open waits and reuses it */
    flight: tokio::sync::Mutex<()>,
}

impl ProbeCache {
    /* force probes every agent; else only stale or invalidated ones */
    pub async fn views<F, Fut>(&self, now: Instant, force: bool, probe: F) -> Vec<AgentCliView>
    where
        F: Fn(&'static CliSpec) -> Fut,
        Fut: Future<Output = AgentCliView>,
    {
        let _round = self.flight.lock().await;
        let stale: Vec<&'static CliSpec> = MANAGED
            .iter()
            .filter(|spec| force || self.is_stale(spec.harness, now))
            .collect();
        let fresh = futures::future::join_all(stale.into_iter().map(&probe)).await;

        {
            let mut entries = lock(&self.entries);

            for view in fresh {
                entries.insert(view.harness, Entry { at: now, view });
            }
        }

        let entries = lock(&self.entries);

        MANAGED
            .iter()
            .filter_map(|spec| entries.get(&spec.harness))
            .map(|entry| entry.view.clone())
            .collect()
    }

    fn is_stale(&self, harness: Harness, now: Instant) -> bool {
        lock(&self.entries)
            .get(&harness)
            .is_none_or(|entry| now.saturating_duration_since(entry.at) >= TTL)
    }

    /* a run just showed this CLI changed: the next read probes it */
    pub fn invalidate(&self, harness: Harness) {
        lock(&self.entries).remove(&harness);
    }
}

#[cfg(test)]
#[path = "agent-cli-cache-tests.rs"]
mod tests;
