use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use tokio::sync::{oneshot, watch};

use crate::http::Endpoint;
use crate::server_diagnostics::ServerDiagnostics;
use crate::server_start::spawn_server;

#[derive(Debug, Clone)]
pub struct Live {
    pub endpoint: Endpoint,
    pub exited: watch::Receiver<bool>,
    pub diagnostics: ServerDiagnostics,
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
    /* dropping this kills the server's group */
    pub _stop: oneshot::Sender<()>,
}

impl ServerProcess {
    fn usable(&self) -> bool {
        let failed = matches!(&*self.ready.borrow(), Some(Err(_)));

        !failed && !*self.exited.borrow()
    }

    fn starting(&self) -> Starting {
        Starting {
            group: self.group,
            ready: self.ready.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Starting {
    pub group: u32,
    ready: Readiness,
}

impl Starting {
    pub async fn live(mut self) -> Result<Live, String> {
        match self.ready.wait_for(Option::is_some).await {
            Ok(ready) => ready
                .clone()
                .unwrap_or_else(|| Err("opencode readiness unset".to_owned())),
            Err(_) => Err("opencode server startup was abandoned".to_owned()),
        }
    }
}

pub struct ServerSlot {
    start_limit: Duration,
    current: Mutex<Option<ServerProcess>>,
}

impl ServerSlot {
    pub fn new(start_limit: Duration) -> Self {
        Self {
            start_limit,
            current: Mutex::new(None),
        }
    }

    /* never starts one */
    pub fn running(&self) -> Option<Live> {
        let current = self.current.lock().ok()?;
        let process = current.as_ref().filter(|process| process.usable())?;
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

        if let Some(process) = current.as_ref()
            && process.usable()
        {
            return Ok(process.starting());
        }

        *current = None;

        let process = spawn_server(binary, cwd, self.start_limit)?;
        let starting = process.starting();

        *current = Some(process);

        Ok(starting)
    }
}
