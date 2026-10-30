use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use markhor_contract::adapter::AdapterNotes;
use tokio::sync::{oneshot, watch};

use crate::http::Endpoint;
use crate::server_diagnostics::ServerDiagnostics;
use crate::server_idle::stop_when_idle;
use crate::server_lease::{BinaryStamp, Current, Lease, Usage, binary_stamp};
use crate::server_start::spawn_server;

#[derive(Debug, Clone)]
pub struct Live {
    pub endpoint: Endpoint,
    pub exited: watch::Receiver<bool>,
    pub diagnostics: ServerDiagnostics,
    pub usage: Arc<Usage>,
}

impl Live {
    pub fn is_gone(&self) -> bool {
        *self.exited.borrow()
    }
}

pub type Readiness = watch::Receiver<Option<Result<Live, String>>>;

pub struct ServerProcess {
    pub group: u32,
    pub ready: Readiness,
    pub exited: watch::Receiver<bool>,
    pub usage: Arc<Usage>,
    pub binary: Option<BinaryStamp>,
    /* dropping this kills the server's group */
    pub _stop: oneshot::Sender<()>,
}

#[derive(Debug, PartialEq, Eq)]
enum Fate {
    Reuse,
    /* suspect, but leased work would die with it */
    Keep,
    Retire,
}

impl ServerProcess {
    /* one decision: health is read once, under the slot lock that owns leases */
    fn fate(&self, binary: Option<&BinaryStamp>) -> Fate {
        let failed = matches!(&*self.ready.borrow(), Some(Err(_)));

        if failed || *self.exited.borrow() {
            return Fate::Retire;
        }

        if self.usage.hung() {
            return match self.usage.in_use() {
                true => Fate::Keep,
                false => Fate::Retire,
            };
        }

        match self.outdated(binary) {
            true => Fate::Retire,
            false => Fate::Reuse,
        }
    }

    fn usable(&self, binary: Option<&BinaryStamp>) -> bool {
        self.fate(binary) == Fate::Reuse
    }

    /* a busy server keeps its old binary */
    fn outdated(&self, binary: Option<&BinaryStamp>) -> bool {
        let changed = matches!((&self.binary, binary), (Some(was), Some(now)) if was != now);

        changed && self.usage.quiet()
    }

    fn starting(&self) -> Starting {
        Starting {
            group: self.group,
            ready: self.ready.clone(),
            lease: self.usage.lease(),
        }
    }
}

#[derive(Debug)]
pub struct Starting {
    pub group: u32,
    ready: Readiness,
    pub lease: Lease,
}

impl Starting {
    pub async fn live(&self) -> Result<Live, String> {
        let mut ready = self.ready.clone();

        match ready.wait_for(Option::is_some).await {
            Ok(ready) => ready
                .clone()
                .unwrap_or_else(|| Err("opencode readiness unset".to_owned())),
            Err(_) => Err("opencode server startup was abandoned".to_owned()),
        }
    }
}

pub struct ServerSlot {
    start_limit: Duration,
    idle_limit: Duration,
    current: Arc<Current>,
    notes: OnceLock<AdapterNotes>,
}

impl ServerSlot {
    pub fn new(start_limit: Duration, idle_limit: Duration) -> Self {
        Self {
            start_limit,
            idle_limit,
            current: Arc::new(Mutex::new(None)),
            notes: OnceLock::new(),
        }
    }

    pub fn attach(&self, notes: AdapterNotes) {
        if self.notes.set(notes).is_err() {
            tracing::warn!("opencode adapter notes were already attached");
        }
    }

    /* never starts one */
    pub fn running(&self) -> Option<Live> {
        let current = self.current.lock().ok()?;
        let process = current.as_ref().filter(|process| process.usable(None))?;
        let ready = process.ready.borrow();

        match &*ready {
            Some(Ok(live)) if !live.is_gone() => Some(live.clone()),
            _ => None,
        }
    }

    /* sync: start_turn reports the group at once */
    pub fn ensure(&self, binary: &Path, cwd: &str) -> Result<Starting, String> {
        let mut current = self
            .current
            .lock()
            .map_err(|_| "opencode server slot is poisoned".to_owned())?;

        let stamp = binary_stamp(binary);

        match current.as_ref().map(|process| process.fate(stamp.as_ref())) {
            Some(Fate::Reuse) => {
                if let Some(process) = current.as_ref() {
                    process.usage.serves(cwd);

                    return Ok(process.starting());
                }
            }
            Some(Fate::Keep) => {
                return Err(
                    "the OpenCode server stopped answering while other work holds it".to_owned(),
                );
            }
            Some(Fate::Retire) | None => {}
        }

        *current = None;

        let mut process = spawn_server(binary, cwd, self.start_limit, self.notes.get())?;
        let starting = process.starting();
        let idle = stop_when_idle(
            Arc::downgrade(&self.current),
            process.usage.clone(),
            self.idle_limit,
            process.exited.clone(),
        );

        process.usage.serves(cwd);
        process.binary = stamp;
        *current = Some(process);
        tokio::spawn(idle);

        Ok(starting)
    }
}

#[cfg(test)]
#[path = "server-tests.rs"]
mod tests;
