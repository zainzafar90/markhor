use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::{mpsc, oneshot, watch};
use zenro_contract::adapter::{
    Adapter, AdapterError, Capabilities, ProbeReply, TurnHandle, TurnRequest, probe_answer,
};
use zenro_contract::agent_commands::AgentCommand;
use zenro_contract::ids::ConversationId;
use zenro_contract::model_list::ProbedModels;
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};
use zenro_contract::session_store::SessionStore;
use zenro_contract::usage_limits::LimitsSource;
use zenro_contract::warm::{Parking, WarmActivity, WarmRelease, released};

use crate::agent_process::Agent;
use crate::claude_binary::{BINARY_ENV, configured_binary};
use crate::command_list::probe_commands;
use crate::launch::{spawn_agent, validate_request};
use crate::model_list::claude_models;
use crate::parked_agent::ParkedClaude;
use crate::process_owner::ProcessOwner;
use crate::session_lost::Respawn;
use crate::session_store::ClaudeSessions;
pub use crate::timeouts::Timeouts;
use crate::transcript::{CONFIG_DIR_ENV, default_config_root, reconcile_session};
use crate::turn::{TurnSetup, run_turn};

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;

pub struct ClaudeAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    config_root: Option<PathBuf>,
    sessions: ClaudeSessions,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
    /* dropping this ends every parked process */
    parking: Arc<Parking<ParkedClaude>>,
    process_owner: Option<ProcessOwner>,
}

impl ClaudeAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());
        let config_root =
            default_config_root(std::env::var_os(CONFIG_DIR_ENV), std::env::var_os("HOME"));

        Self {
            binary: configured_binary(binary, std::env::var_os(BINARY_ENV)),
            timeouts,
            sessions: ClaudeSessions {
                root: config_root.clone(),
            },
            config_root,
            shutdown,
            parking: Arc::default(),
            process_owner: None,
        }
    }

    pub fn with_config_root(mut self, config_root: PathBuf) -> Self {
        self.sessions.root = Some(config_root.clone());
        self.config_root = Some(config_root);

        self
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }

    pub fn with_process_owner(mut self, owner: ProcessOwner) -> Self {
        self.process_owner = Some(owner);

        self
    }

    fn warm_process(&self, conversation_id: ConversationId) -> Option<ParkedClaude> {
        let mut parked = self.parking.take(conversation_id)?;

        parked.alive().then_some(parked)
    }
}

impl Adapter for ClaudeAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: false,
            interrupt: true,
            model_in_place: true,
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let agent = match self.warm_process(request.conversation_id) {
            Some(process) => Agent::Warm(process),
            None => spawn_agent(&self.binary, &request, self.config_root.as_deref())?,
        };

        let leader = agent.leader();

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);
        let (answers_tx, answers_rx) = mpsc::channel(DECISION_BUFFER);

        let setup = TurnSetup {
            request,
            agent,
            parking: Arc::clone(&self.parking),
            events: events_tx,
            interrupt: interrupt_rx,
            decisions: decisions_rx,
            answers: answers_rx,
            shutdown: self.shutdown.subscribe(),
            timeouts: self.timeouts,
            respawn: Respawn {
                binary: self.binary.clone(),
                config_root: self.config_root.clone(),
            },
            process_owner: self.process_owner.clone(),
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

    /* the initialize handshake's own catalog */
    fn probe_commands(&self, cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_commands(&self.binary, cwd)
    }

    fn release_warm(&self, conversation_id: ConversationId) -> WarmRelease {
        match self.parking.take(conversation_id) {
            Some(parked) => parked.release(),
            None => released(),
        }
    }

    fn warm_chats(&self) -> Vec<ConversationId> {
        self.parking.live(ParkedClaude::alive)
    }

    fn warm_activity(&self, conversation_id: ConversationId) -> Option<WarmActivity> {
        self.parking
            .inspect(conversation_id, ParkedClaude::activity)
    }

    /* rate_limit_event frames during turns */
    fn limits_source(&self) -> LimitsSource {
        LimitsSource::Reported
    }

    fn sessions(&self) -> Option<&dyn SessionStore> {
        Some(&self.sessions)
    }
}
