use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;
use zenro_contract::adapter::{Adapter, ProbeError};
use zenro_contract::agent_commands::AgentCommand;
use zenro_contract::harness::Harness;

use crate::models::catalog::wall_clock_now;
use crate::probe_deadline::answer_within;

pub const COMMANDS_TTL: Duration = Duration::from_secs(300);
const MAX_SLOTS: usize = 32;

#[derive(Debug, Clone)]
struct Cached {
    commands: Vec<AgentCommand>,
    fetched: Instant,
    fetched_at: Option<String>,
}

type Slot = Arc<Mutex<Option<Cached>>>;
type Key = (Harness, PathBuf);

/* commands null: unknown, never an empty guess */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub commands: Option<Vec<AgentCommand>>,
    pub fetched_at: Option<String>,
    pub problem: Option<String>,
}

/* per agent and folder, in memory only */
pub struct CommandCatalog {
    ttl: Duration,
    slots: std::sync::Mutex<HashMap<Key, (Instant, Slot)>>,
}

impl Default for CommandCatalog {
    fn default() -> Self {
        Self::new(COMMANDS_TTL)
    }
}

impl CommandCatalog {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            slots: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /* slot lock held while probing: single flight */
    pub async fn list(&self, harness: Harness, adapter: Arc<dyn Adapter>, cwd: &Path) -> Listed {
        let slot = self.slot((harness, cwd.to_path_buf()));
        let mut cached = slot.lock().await;
        let now = Instant::now();

        if let Some(fresh) = cached
            .as_ref()
            .filter(|c| now.saturating_duration_since(c.fetched) < self.ttl)
        {
            return served(fresh, None);
        }

        match answer_within(adapter.probe_commands(cwd), "command list").await {
            Ok(commands) => keep(&mut cached, commands, now),
            Err(ProbeError::Unsupported) => keep(&mut cached, Vec::new(), now),
            Err(error) => {
                tracing::info!(harness = harness.as_str(), %error, "command list probe gave nothing");

                match cached.as_ref() {
                    Some(last) => served(last, Some(error.to_string())),
                    None => Listed {
                        commands: None,
                        fetched_at: None,
                        problem: Some(error.to_string()),
                    },
                }
            }
        }
    }

    fn slot(&self, key: Key) -> Slot {
        let mut slots = match self.slots.lock() {
            Ok(slots) => slots,
            Err(poisoned) => poisoned.into_inner(),
        };
        let now = Instant::now();

        if !slots.contains_key(&key) && slots.len() >= MAX_SLOTS {
            let oldest = slots
                .iter()
                .min_by_key(|(_, (used, _))| *used)
                .map(|(key, _)| key.clone());

            if let Some(oldest) = oldest {
                slots.remove(&oldest);
            }
        }

        let entry = slots.entry(key).or_insert_with(|| (now, Slot::default()));

        entry.0 = now;
        entry.1.clone()
    }
}

fn keep(cached: &mut Option<Cached>, commands: Vec<AgentCommand>, now: Instant) -> Listed {
    let entry = Cached {
        commands,
        fetched: now,
        fetched_at: wall_clock_now(),
    };
    let listed = served(&entry, None);

    *cached = Some(entry);
    listed
}

fn served(cached: &Cached, problem: Option<String>) -> Listed {
    Listed {
        commands: Some(cached.commands.clone()),
        fetched_at: cached.fetched_at.clone(),
        problem,
    }
}

#[cfg(test)]
#[path = "agent-command-catalog-tests.rs"]
mod tests;
