use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::{mpsc, oneshot, watch};
use zenro_contract::adapter::{
    Adapter, AdapterError, Capabilities, CutError, CutPoint, CutQuery, ProbeReply, TurnHandle,
    TurnRequest, probe_answer,
};
use zenro_contract::agent_commands::{AgentCommand, compact_command};
use zenro_contract::ids::ConversationId;
use zenro_contract::model_list::{ModelSource, ProbedModels};
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};
use zenro_contract::session_store::SessionStore;
use zenro_contract::usage_limits::{LimitsSource, ObservedLimits};
use zenro_contract::warm::{Parking, WarmActivity, WarmRelease, released};

use crate::app_server_probe::{read_limits, spawn_probe};
use crate::codex_live::claim_agent;
use crate::codex_parked::ParkedCodex;
use crate::cut::resolve_cut;
use crate::launch::{
    APP_SERVER, BINARY_ENV, configured_binary, resolve_binary, spawn_app_server, validate_request,
};
use crate::model_list::list_models;
use crate::reconcile::reconcile_thread;
use crate::reference::ReferenceGuard;
use crate::session_store::CodexSessions;
pub use crate::timeouts::Timeouts;
use crate::turn::{TurnSetup, run_turn};

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;

pub struct CodexAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
    parking: Arc<Parking<ParkedCodex>>,
    sessions: CodexSessions,
}

impl CodexAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, std::env::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
            parking: Arc::default(),
            sessions: CodexSessions::from_env(),
        }
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }

    pub fn with_codex_home(mut self, home: PathBuf) -> Self {
        self.sessions.root = Some(home);

        self
    }
}

impl Adapter for CodexAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: true,
            interrupt: true,
            model_in_place: true,
            fork: true,
        }
    }

    fn resolve_cut(&self, query: CutQuery) -> Result<CutPoint, CutError> {
        resolve_cut(&self.binary, &query)
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let guard = ReferenceGuard::new(&request.cwd, &request.references)?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let (agent, leader) = claim_agent(&self.parking, &self.binary, &request)?;

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);
        let (answers_tx, answers_rx) = mpsc::channel(DECISION_BUFFER);
        let (steers_tx, steers_rx) = mpsc::channel(DECISION_BUFFER);

        let setup = TurnSetup {
            request,
            guard,
            agent,
            parking: Arc::clone(&self.parking),
            events: events_tx,
            interrupt: interrupt_rx,
            decisions: decisions_rx,
            answers: answers_rx,
            steers: steers_rx,
            shutdown: self.shutdown.subscribe(),
            timeouts: self.timeouts,
        };

        runtime.spawn(run_turn(setup));

        Ok(TurnHandle {
            steers: steers_tx,
            events: events_rx,
            interrupt: interrupt_tx,
            decisions: decisions_tx,
            process_group: Some(leader),
            answers: answers_tx,
        })
    }

    fn reconcile(
        &self,
        request: ReconcileRequest,
    ) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
        let (sender, receiver) = oneshot::channel();

        /* Codex never picks a non-UUID id */
        if !request.resume && uuid::Uuid::parse_str(&request.native_session_id.0).is_err() {
            let _ = sender.send(Reconciled::NotStarted {
                evidence: "codex never assigned this thread".to_owned(),
            });

            return Ok(receiver);
        }

        if !std::path::Path::new(&request.cwd).is_dir() {
            return Err(AdapterError::InvalidRequest(
                "cwd is not an existing directory".to_owned(),
            ));
        }

        let binary = resolve_binary(&self.binary, std::env::var_os("PATH"))?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let (child, group, _) = spawn_app_server(&binary, &request.cwd, &APP_SERVER)?;
        let limit = self.timeouts.reconcile;

        runtime.spawn(async move {
            let answer = reconcile_thread(child, group, &request, limit).await;

            if sender.send(answer).is_err() {
                tracing::debug!("reconcile answer had no listener");
            }
        });

        Ok(receiver)
    }

    /* model/list, paged; never starts a thread */
    fn probe_models(&self, cwd: &Path) -> ProbeReply<ProbedModels> {
        spawn_probe(&self.binary, cwd, |rpc| async move {
            let models = list_models(rpc).await?;

            Ok(ProbedModels {
                source: ModelSource::Agent,
                models,
            })
        })
    }

    /* app-server lists none; Zenro routes /compact */
    fn probe_commands(&self, _cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_answer(Ok(vec![compact_command()]))
    }

    /* account/read and account/rateLimits/read */
    fn probe_limits(&self, cwd: &Path) -> ProbeReply<ObservedLimits> {
        spawn_probe(&self.binary, cwd, read_limits)
    }

    fn release_warm(&self, conversation_id: ConversationId) -> WarmRelease {
        match self.parking.take(conversation_id) {
            Some(parked) => parked.release(),
            None => released(),
        }
    }

    fn warm_activity(&self, conversation_id: ConversationId) -> Option<WarmActivity> {
        self.parking.inspect(conversation_id, ParkedCodex::activity)
    }

    fn warm_chats(&self) -> Vec<ConversationId> {
        self.parking.live(ParkedCodex::alive)
    }

    fn limits_source(&self) -> LimitsSource {
        LimitsSource::Reported
    }

    fn sessions(&self) -> Option<&dyn SessionStore> {
        Some(&self.sessions)
    }
}
