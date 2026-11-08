use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures::future::join_all;
use markhor_contract::adapter::{Adapter, ProbeError};
use markhor_contract::harness::Harness;
use markhor_contract::model_list::{AgentModels, ModelInfo, ModelSource, ProbedModels};
use markhor_contract::usage_limits::rfc3339_from_unix;
use tokio::sync::Mutex;
use tokio::time::Instant;

use crate::probe_deadline::{ACP_PROBE_DEADLINE, PROBE_DEADLINE, answer_in};
use crate::sync::poison_lock::lock;

#[path = "model-catalog-project.rs"]
mod project;

pub const MODELS_TTL: Duration = Duration::from_secs(600);
const MAX_FOLDER_SLOTS: usize = 64;

#[derive(Debug, Clone)]
struct Cached {
    source: ModelSource,
    models: Vec<ModelInfo>,
    fetched: Instant,
    /* null for a static list: nothing was fetched */
    fetched_at: Option<String>,
}

#[derive(Default)]
struct Held {
    good: Option<Cached>,
    failure: Option<(Instant, AgentModels)>,
}

type Slot = Arc<Mutex<Held>>;

/* per ACP agent or OpenCode folder */
type Key = (Harness, Option<String>);

pub type AgentEntry = (Harness, Arc<dyn Adapter>);

/* last good list per agent, in memory only */
pub struct ModelCatalog {
    ttl: Duration,
    slots: std::sync::Mutex<HashMap<Key, Slot>>,
}

impl Default for ModelCatalog {
    fn default() -> Self {
        Self::new(MODELS_TTL)
    }
}

impl ModelCatalog {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            slots: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /* never fails: falls back or reads unknown */
    pub async fn list(&self, agents: Vec<AgentEntry>, cwd: &Path) -> Vec<AgentModels> {
        join_all(
            agents
                .into_iter()
                .map(|(harness, adapter)| self.one((harness, None), adapter, cwd, PROBE_DEADLINE)),
        )
        .await
    }

    /* starts the agent and opens a session */
    pub async fn acp_agent(&self, id: &str, adapter: Arc<dyn Adapter>, cwd: &Path) -> AgentModels {
        let key = (Harness::Acp, Some(id.to_owned()));

        self.one(key, adapter, cwd, ACP_PROBE_DEADLINE).await
    }

    /* slot lock held while probing: single flight */
    async fn one(
        &self,
        key: Key,
        adapter: Arc<dyn Adapter>,
        cwd: &Path,
        limit: Duration,
    ) -> AgentModels {
        let harness = key.0;
        let slot = self.slot(key);
        let mut cached = slot.lock().await;
        let now = Instant::now();

        if let Some((_, reply)) = cached.failure.as_ref().filter(|(at, _)| {
            now.saturating_duration_since(*at) < self.ttl.min(Duration::from_secs(30))
        }) {
            return reply.clone();
        }

        if let Some(fresh) = cached
            .good
            .as_ref()
            .filter(|c| now.saturating_duration_since(c.fetched) < self.ttl)
        {
            return served(harness, fresh, fresh.source, None);
        }

        match answer_in(limit, adapter.probe_models(cwd), "model list").await {
            Ok(probed) => {
                let entry = entry(probed, now);
                let reply = served(harness, &entry, entry.source, None);

                cached.good = Some(entry);
                cached.failure = None;
                reply
            }
            Err(error) => {
                let reply = fallback(harness, cached.good.as_ref(), &error);

                cached.failure = Some((Instant::now(), reply.clone()));

                reply
            }
        }
    }

    fn slot(&self, key: Key) -> Slot {
        let mut slots = lock(&self.slots);

        if !slots.contains_key(&key) && slots.len() >= MAX_FOLDER_SLOTS {
            let idle = slots
                .iter()
                .find(|(held, slot)| held.0 == Harness::Opencode && Arc::strong_count(slot) == 1)
                .map(|(held, _)| held.clone());

            if let Some(idle) = idle {
                slots.remove(&idle);
            }
        }

        slots.entry(key).or_default().clone()
    }
}

fn entry(probed: ProbedModels, now: Instant) -> Cached {
    let fetched_at = match probed.source {
        ModelSource::Static => None,
        ModelSource::Agent | ModelSource::Cache => wall_clock_now(),
    };

    Cached {
        source: probed.source,
        models: probed.models,
        fetched: now,
        fetched_at,
    }
}

fn fallback(harness: Harness, cached: Option<&Cached>, error: &ProbeError) -> AgentModels {
    tracing::info!(harness = harness.as_str(), %error, "model list probe gave nothing");

    match cached {
        Some(last) => served(harness, last, ModelSource::Cache, Some(error.to_string())),
        None => AgentModels {
            harness,
            source: None,
            fetched_at: None,
            models: None,
            problem: Some(error.to_string()),
        },
    }
}

fn served(
    harness: Harness,
    cached: &Cached,
    source: ModelSource,
    problem: Option<String>,
) -> AgentModels {
    AgentModels {
        harness,
        source: Some(source),
        fetched_at: cached.fetched_at.clone(),
        models: Some(cached.models.clone()),
        problem,
    }
}

pub fn wall_clock_now() -> Option<String> {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();

    rfc3339_from_unix(i64::try_from(seconds).ok()?)
}

#[cfg(test)]
#[path = "model-catalog-tests.rs"]
mod tests;
