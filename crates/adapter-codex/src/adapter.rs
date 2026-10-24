use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use zenro_contract::adapter::{Adapter, AdapterError, Capabilities, TurnHandle, TurnRequest};

use crate::group::ProcessGroup;
use crate::launch::{
    BINARY_ENV, configured_binary, resolve_binary, turn_command, validate_request,
};
use crate::turn::{TurnSetup, run_turn};

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub handshake: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
    pub kill_grace: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            handshake: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
            kill_grace: Duration::from_secs(2),
        }
    }
}

pub struct CodexAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
}

impl CodexAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, std::env::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
        }
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }
}

impl Adapter for CodexAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: false,
            interrupt: true,
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let binary = resolve_binary(&self.binary, std::env::var_os("PATH"))?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let mut child = turn_command(&binary, &request)
            .spawn()
            .map_err(|error| AdapterError::Spawn(format!("{}: {error}", binary.display())))?;

        let group = match child.id().map(ProcessGroup::from_leader) {
            Some(Ok(group)) => group,
            _ => {
                if let Err(error) = child.start_kill() {
                    tracing::warn!(%error, "could not kill unowned codex child");
                }

                return Err(AdapterError::Spawn(
                    "agent process group unavailable".to_owned(),
                ));
            }
        };

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);

        let setup = TurnSetup {
            request,
            child,
            group,
            events: events_tx,
            interrupt: interrupt_rx,
            decisions: decisions_rx,
            shutdown: self.shutdown.subscribe(),
            timeouts: self.timeouts,
        };

        runtime.spawn(run_turn(setup));

        Ok(TurnHandle {
            events: events_rx,
            interrupt: interrupt_tx,
            decisions: decisions_tx,
            process_group: None,
        })
    }
}
