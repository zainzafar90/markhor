use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use zenro_contract::adapter::{Adapter, AdapterError, Capabilities, TurnHandle, TurnRequest};

use crate::launch::{BINARY_ENV, configured_binary, resolve_binary, validate_request};
use crate::server::ServerSlot;
use crate::turn::{TurnSetup, run_turn};

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub start: Duration,
    pub request: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            start: Duration::from_secs(30),
            request: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
        }
    }
}

pub struct OpenCodeAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    /* dropped first: turns see shutdown, not death */
    shutdown: watch::Sender<()>,
    /* last owner; dropping it kills the server */
    server: Arc<ServerSlot>,
}

impl OpenCodeAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, std::env::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
            server: Arc::new(ServerSlot::new(timeouts.start)),
        }
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }
}

impl Adapter for OpenCodeAdapter {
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

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);

        let setup = TurnSetup {
            request,
            binary,
            server: Arc::clone(&self.server),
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
