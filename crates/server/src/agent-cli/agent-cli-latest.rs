/* ported from T3 Code (MIT): packages/provider-core/src/server/ProviderLatestVersions.ts */
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use markhor_contract::agent_version::AgentVersion;
use markhor_contract::harness::Harness;
use tokio::sync::OnceCell;

use crate::sync::poison_lock::lock;

pub const FOUND_TTL: Duration = Duration::from_secs(60 * 60);
pub const MISSING_TTL: Duration = Duration::from_secs(60);

/* the answer, and when it stops being fresh */
type Slot = Arc<OnceCell<(Option<AgentVersion>, Instant)>>;

/* no timer; staleness is checked on ask */
#[derive(Default)]
pub struct LatestVersions {
    slots: Mutex<HashMap<&'static str, Slot>>,
}

impl LatestVersions {
    /* callers racing on one package share one lookup */
    pub async fn cached<F, Fut>(
        &self,
        package: &'static str,
        now: Instant,
        lookup: F,
    ) -> Option<AgentVersion>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Option<AgentVersion>>,
    {
        let slot = self.slot(package, now);
        let (found, _) = slot
            .get_or_init(|| async {
                let found = lookup().await;
                let ttl = if found.is_some() {
                    FOUND_TTL
                } else {
                    MISSING_TTL
                };

                (found, now + ttl)
            })
            .await;

        *found
    }

    fn slot(&self, package: &'static str, now: Instant) -> Slot {
        let mut slots = lock(&self.slots);

        if let Some(slot) = slots.get(package)
            && slot.get().is_none_or(|(_, expires)| *expires > now)
        {
            return slot.clone();
        }

        let fresh = Slot::default();

        slots.insert(package, fresh.clone());

        fresh
    }

    /* Refresh asks again */
    pub fn clear(&self) {
        lock(&self.slots).clear();
    }
}

/* the registry package each agent ships as */
pub fn package_of(harness: Harness) -> Option<&'static str> {
    match harness {
        Harness::Claude => Some("@anthropic-ai/claude-code"),
        Harness::Codex => Some("@openai/codex"),
        Harness::Opencode => Some("@opencode/cli"),
        Harness::Pi => Some("@earendil-works/pi-coding-agent"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "agent-cli-latest-tests.rs"]
mod tests;
