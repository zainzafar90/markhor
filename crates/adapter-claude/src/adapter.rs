use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use zenro_contract::adapter::{
    Adapter, AdapterError, Capabilities, ProbeReply, TurnHandle, TurnRequest, probe_answer,
};
use zenro_contract::model_list::ProbedModels;
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};
use zenro_contract::usage_limits::LimitsSource;

use crate::claude_binary::{BINARY_ENV, configured_binary, resolve_binary};
use crate::group::ProcessGroup;
use crate::launch::{turn_command, validate_request};
use crate::model_list::claude_models;
use crate::reference::ReferenceGuard;
use crate::transcript::{CONFIG_DIR_ENV, default_config_root, reconcile_session};
use crate::turn::{TurnSetup, run_turn};

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub init: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
    pub kill_grace: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            init: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
            kill_grace: Duration::from_secs(2),
        }
    }
}

pub struct ClaudeAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    config_root: Option<PathBuf>,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
}

impl ClaudeAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, std::env::var_os(BINARY_ENV)),
            timeouts,
            config_root: default_config_root(
                std::env::var_os(CONFIG_DIR_ENV),
                std::env::var_os("HOME"),
            ),
            shutdown,
        }
    }

    pub fn with_config_root(mut self, config_root: PathBuf) -> Self {
        self.config_root = Some(config_root);

        self
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }
}

impl Adapter for ClaudeAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: false,
            interrupt: true,
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let guard = ReferenceGuard::new(&request.cwd, &request.references)?;
        let binary = resolve_binary(&self.binary, std::env::var_os("PATH"))?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let mut child = turn_command(&binary, &request, &guard, self.config_root.as_deref())
            .spawn()
            .map_err(|error| AdapterError::Spawn(format!("{}: {error}", binary.display())))?;

        let leader = child.id();

        let group = match leader.map(ProcessGroup::from_leader) {
            Some(Ok(group)) => group,
            _ => {
                if let Err(error) = child.start_kill() {
                    tracing::warn!(%error, "could not kill unowned claude child");
                }

                return Err(AdapterError::Spawn(
                    "agent process group unavailable".to_owned(),
                ));
            }
        };

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);
        let (answers_tx, answers_rx) = mpsc::channel(DECISION_BUFFER);

        let setup = TurnSetup {
            request,
            guard,
            child,
            group,
            events: events_tx,
            interrupt: interrupt_rx,
            decisions: decisions_rx,
            answers: answers_rx,
            shutdown: self.shutdown.subscribe(),
            timeouts: self.timeouts,
        };

        runtime.spawn(run_turn(setup));

        Ok(TurnHandle {
            events: events_rx,
            interrupt: interrupt_tx,
            decisions: decisions_tx,
            process_group: leader,
            answers: answers_tx,
        })
    }

    fn reconcile(
        &self,
        request: ReconcileRequest,
    ) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
        if uuid::Uuid::parse_str(&request.native_session_id.0).is_err() {
            return Err(AdapterError::InvalidRequest(
                "native session id must be a UUID".to_owned(),
            ));
        }

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let config_root = self.config_root.clone();
        let (sender, receiver) = oneshot::channel();

        runtime.spawn_blocking(move || {
            let verdict = reconcile_session(config_root.as_deref(), &request);

            if sender.send(verdict).is_err() {
                tracing::debug!("reconcile answered after its receiver closed");
            }
        });

        Ok(receiver)
    }

    /* static: Claude Code has no list call */
    fn probe_models(&self, _cwd: &Path) -> ProbeReply<ProbedModels> {
        probe_answer(Ok(claude_models(|key| {
            std::env::var(key).ok().filter(|value| !value.is_empty())
        })))
    }

    /* rate_limit_event frames during turns */
    fn limits_source(&self) -> LimitsSource {
        LimitsSource::Reported
    }
}
