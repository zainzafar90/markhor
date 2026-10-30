use std::path::PathBuf;

use markhor_contract::adapter::{Adapter, AdapterError, Capabilities, TurnHandle, TurnRequest};
use tokio::sync::{mpsc, watch};

use crate::cursor_version::refuse_old_cursor;
use crate::launch::{
    ARG_PROMPT_MAX, BINARY_ENV, configured_binary, resolve_binary, spawn_cursor, turn_args,
    validate_request,
};
pub use crate::timeouts::Timeouts;
use crate::turn::{TurnSetup, run_turn};
use crate::turn_state::Channels;

const EVENT_BUFFER: usize = 256;

pub struct CursorAdapter {
    binary: Option<PathBuf>,
    timeouts: Timeouts,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
}

impl CursorAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, markhor_contract::env_names::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
        }
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }
}

impl Adapter for CursorAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: false,
            interrupt: true,
            model_in_place: false,
            fork: false,
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;
        let binary = resolve_binary(self.binary.as_deref(), std::env::var_os("PATH"))?;

        refuse_old_cursor(&binary)?;

        let group = spawn_cursor(&binary, &request, &turn_args(&request))?;
        let leader = group.leader();
        let stdin_prompt = (request.text.len() > ARG_PROMPT_MAX).then(|| request.text.clone());
        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, _) = mpsc::channel(1);
        let (answers_tx, _) = mpsc::channel(1);
        let (steers_tx, _) = mpsc::channel(1);

        runtime.spawn(run_turn(TurnSetup {
            group,
            stdin_prompt,
            events: events_tx,
            channels: Channels {
                interrupt: interrupt_rx,
                shutdown: self.shutdown.subscribe(),
            },
            timeouts: self.timeouts,
        }));

        Ok(TurnHandle {
            steers: steers_tx,
            events: events_rx,
            interrupt: interrupt_tx,
            decisions: decisions_tx,
            answers: answers_tx,
            process_group: Some(leader),
        })
    }
}
