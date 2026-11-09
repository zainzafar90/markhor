use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::adapter::{Adapter, ProbeReply};
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::harness::Harness;
use tokio::sync::{Mutex, OwnedMutexGuard, OwnedSemaphorePermit, Semaphore, oneshot};
use tokio::time::{Instant, timeout};

use crate::probe_deadline::PROBE_DEADLINE;
use crate::sync::poison_lock::lock;

#[path = "agent-command-state.rs"]
mod state;

use state::State;

pub const COMMANDS_TTL: Duration = Duration::from_secs(300);
const MAX_SLOTS: usize = 32;
const MAX_PROBES: usize = 4;

type Slot = Arc<Mutex<State>>;
type Key = (Harness, Option<AcpAgentId>, PathBuf);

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
    admission: Arc<Semaphore>,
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
            admission: Arc::new(Semaphore::new(MAX_PROBES)),
        }
    }

    /* acp chats are keyed per agent */
    /* slot lock held while probing: single flight */
    pub async fn list(
        &self,
        (harness, agent): (Harness, Option<AcpAgentId>),
        adapter: Arc<dyn Adapter>,
        cwd: &Path,
    ) -> Listed {
        let Some(slot) = self.slot((harness, agent, cwd.to_path_buf())) else {
            return State::default().failed("command catalog is busy".into());
        };
        let Ok(mut state) = timeout(PROBE_DEADLINE, slot.lock_owned()).await else {
            return State::default().failed("command list probe is still running".into());
        };

        if let Some(fresh) = state.fresh(self.ttl) {
            return fresh;
        }

        let Ok(permit) = self.admission.clone().try_acquire_owned() else {
            return state.failed("command probe capacity reached; try again shortly".into());
        };
        let probe = adapter.probe_commands(cwd);
        let (sender, receiver) = oneshot::channel();

        tokio::spawn(probe_owned(state, permit, probe, sender, adapter));

        receiver.await.unwrap_or_else(|_| {
            State::default().failed("command list worker dropped its reply".into())
        })
    }

    /* mid-turn list, never a probe; true if changed */
    pub fn push(&self, key: Key, commands: Vec<AgentCommand>) -> bool {
        let Some(slot) = self.slot(key) else {
            tracing::debug!("command catalog is busy; a pushed list was dropped");

            return false;
        };

        match slot.try_lock() {
            Ok(mut state) => state.replace(commands),
            Err(_) => {
                tracing::debug!("command probe is running; a pushed list was dropped");

                false
            }
        }
    }

    fn slot(&self, key: Key) -> Option<Slot> {
        let mut slots = lock(&self.slots);
        let now = Instant::now();

        if !slots.contains_key(&key) && slots.len() >= MAX_SLOTS {
            let oldest = slots
                .iter()
                .filter(|(_, (_, slot))| Arc::strong_count(slot) == 1)
                .min_by_key(|(_, (used, _))| *used)
                .map(|(key, _)| key.clone())?;

            slots.remove(&oldest);
        }

        let entry = slots.entry(key).or_insert_with(|| (now, Slot::default()));

        entry.0 = now;
        Some(entry.1.clone())
    }
}

async fn probe_owned(
    mut state: OwnedMutexGuard<State>,
    _permit: OwnedSemaphorePermit,
    mut probe: ProbeReply<Vec<AgentCommand>>,
    sender: oneshot::Sender<Listed>,
    /* held: dropping the adapter cuts probe cleanup */
    _adapter: Arc<dyn Adapter>,
) {
    let answer = match timeout(PROBE_DEADLINE, &mut probe).await {
        Ok(answer) => state.answer(answer),
        Err(_) => {
            let failed = state.failed(format!(
                "command list timed out after {}s",
                PROBE_DEADLINE.as_secs()
            ));

            let _ = sender.send(failed);

            /* retain admission until native cleanup settles */
            state.answer(probe.await);

            return;
        }
    };

    let _ = sender.send(answer);
}

#[cfg(test)]
#[path = "agent-command-catalog-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agent-command-admission-tests.rs"]
mod admission_tests;
