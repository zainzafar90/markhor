use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_contract::adapter::{
    Adapter, AdapterError, Capabilities, CutError, CutPoint, CutQuery, ProbeReply, TailQuery,
    TurnHandle, TurnRequest, probe_answer,
};
use markhor_contract::agent_commands::{AgentCommand, compact_command};
use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::McpLoginAsk;
use markhor_contract::model_list::{ModelSource, ProbedModels};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use markhor_contract::session_store::SessionStore;
use markhor_contract::usage_limits::{LimitsSource, ObservedLimits};
use markhor_contract::warm::{Parking, WarmActivity, WarmRelease, released};
use tokio::sync::{mpsc, oneshot, watch};

use crate::app_server_probe::{read_limits, spawn_mcp_login, spawn_probe};
use crate::codex_live::claim_agent;
use crate::codex_parked::ParkedCodex;
use crate::cut::resolve_cut;
use crate::cut_tail::resolve_tail;
use crate::launch::{BINARY_ENV, configured_binary, validate_request};
use crate::model_list::list_models;
use crate::owner::ProcessOwner;
use crate::reconcile::start_reconcile;
use crate::reference::ReferenceGuard;
use crate::session_store::CodexSessions;
pub use crate::timeouts::Timeouts;
use crate::turn::{TurnSetup, run_turn};
use crate::turn_input::review_command;

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;

pub struct CodexAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
    parking: Arc<Parking<ParkedCodex>>,
    sessions: CodexSessions,
    start_owner: Option<ProcessOwner>,
}

impl CodexAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, markhor_contract::env_names::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
            parking: Arc::default(),
            sessions: CodexSessions::from_env(),
            start_owner: None,
        }
    }

    /* cold prompt waits for group record */
    pub fn with_start_owner(mut self, owner: ProcessOwner) -> Self {
        self.start_owner = Some(owner);

        self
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
            references: true,
        }
    }

    fn resolve_cut(&self, query: CutQuery) -> Result<CutPoint, CutError> {
        resolve_cut(&self.binary, &query)
    }

    fn resolve_tail(&self, query: TailQuery) -> Result<String, CutError> {
        resolve_tail(&self.binary, &query)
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
            start_owner: self.start_owner.clone(),
        };

        runtime.spawn(run_turn(setup));

        Ok(TurnHandle {
            steers: steers_tx,
            stops: None,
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
        start_reconcile(&self.binary, self.timeouts.reconcile, request)
    }

    /* model/list, paged; never starts a thread */
    fn probe_models(&self, cwd: &Path) -> ProbeReply<ProbedModels> {
        spawn_probe(&self.binary, cwd, None, |rpc| async move {
            let models = list_models(rpc).await?;

            Ok(ProbedModels {
                source: ModelSource::Agent,
                models,
            })
        })
    }

    fn start_mcp_login(&self, ask: McpLoginAsk<'_>) -> ProbeReply<String> {
        spawn_mcp_login(&self.binary, ask)
    }

    /* app-server lists none; Markhor routes /compact and /review */
    fn probe_commands(&self, _cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_answer(Ok(vec![compact_command(), review_command()]))
    }

    /* account/read and account/rateLimits/read */
    fn probe_limits(&self, cwd: &Path) -> ProbeReply<ObservedLimits> {
        spawn_probe(&self.binary, cwd, None, read_limits)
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
