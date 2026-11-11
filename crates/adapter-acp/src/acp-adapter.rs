use std::path::Path;
use std::sync::Arc;

use markhor_contract::acp_agent::AcpAgentStatus;
use markhor_contract::adapter::{
    Adapter, AdapterError, Capabilities, ProbeReply, TurnHandle, TurnRequest,
};
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::ids::ConversationId;
use markhor_contract::model_list::ProbedModels;
use markhor_contract::warm::{Parking, WarmActivity, WarmRelease};
use tokio::sync::{mpsc, watch};

use crate::acp_caps::Learned;
use crate::acp_commands::probe_commands;
use crate::acp_launch::spawn_agent;
use crate::acp_model_list::probe_models;
use crate::acp_parked::{ParkedAcp, parked_activity, release_parked};
use crate::acp_prompt::Channels;
use crate::acp_spec::{AcpAgentSpec, SpecError};
use crate::acp_timeouts::Timeouts;
use crate::acp_turn::{Agent, Fresh, TurnSetup, run_turn};

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;
const STEER_BUFFER: usize = 1;
const SESSION_ID_MAX: usize = 512;

pub struct AcpAdapter {
    spec: AcpAgentSpec,
    timeouts: Timeouts,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
    /* dropping a parked agent kills it */
    parking: Arc<Parking<ParkedAcp>>,
    learned: Arc<Learned>,
}

impl AcpAdapter {
    pub fn new(spec: AcpAgentSpec, timeouts: Timeouts) -> Result<Self, SpecError> {
        let (shutdown, _) = watch::channel(());

        Ok(Self {
            spec: spec.checked()?,
            timeouts,
            shutdown,
            parking: Arc::default(),
            learned: Arc::default(),
        })
    }

    pub fn spec(&self) -> &AcpAgentSpec {
        &self.spec
    }

    pub fn status(&self) -> AcpAgentStatus {
        self.learned.status()
    }

    /* parked agent of another session is killed */
    fn claim(&self, request: &TurnRequest) -> Result<Agent, AdapterError> {
        let warm = self
            .parking
            .take(request.conversation_id)
            .and_then(|mut parked| parked.reusable(request).then_some(parked));

        if let Some(parked) = warm {
            return Ok(Agent::Warm(Box::new(parked)));
        }

        let spawned = spawn_agent(&self.spec, &request.cwd, request.spawn.origin.as_deref());
        let (group, pipes) =
            spawned.inspect_err(|error| self.learned.record_failure(launch_reason(error)))?;

        Ok(Agent::Cold(Box::new(Fresh { group, pipes })))
    }
}

/* the error text names the command path */
fn launch_reason(error: &AdapterError) -> &'static str {
    match error {
        AdapterError::BinaryNotFound(_) => "the agent's command is missing or not executable",
        _ => "the agent's command could not start",
    }
}

pub fn validate_request(request: &TurnRequest) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));
    let session = &request.native_session_id.0;

    if request.text.trim().is_empty() {
        return invalid("turn text is empty");
    }

    if !Path::new(&request.cwd).is_dir() {
        return invalid("cwd is not an existing directory");
    }

    if !request.references.is_empty() {
        return invalid("an ACP agent cannot keep reference folders read-only");
    }

    if request.resume && (session.is_empty() || session.len() > SESSION_ID_MAX) {
        return invalid("native session id is empty or too long");
    }

    if session.chars().any(char::is_control) {
        return invalid("native session id has a control character");
    }

    Ok(())
}

impl Adapter for AcpAdapter {
    fn capabilities(&self) -> Capabilities {
        self.learned.get()
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;
        let agent = self.claim(&request)?;
        let leader = agent.leader();
        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);
        let (answers_tx, _) = mpsc::channel(DECISION_BUFFER);
        let (steers_tx, _) = mpsc::channel(STEER_BUFFER);
        let channels = Channels {
            interrupt: interrupt_rx,
            shutdown: self.shutdown.subscribe(),
            decisions: decisions_rx,
        };

        runtime.spawn(run_turn(TurnSetup {
            spec: self.spec.clone(),
            request,
            agent,
            parking: Arc::clone(&self.parking),
            events: events_tx,
            channels,
            timeouts: self.timeouts,
            learned: Arc::clone(&self.learned),
        }));

        Ok(TurnHandle {
            events: events_rx,
            interrupt: interrupt_tx,
            decisions: decisions_tx,
            answers: answers_tx,
            steers: steers_tx,
            stops: None,
            process_group: Some(leader),
        })
    }

    fn probe_commands(&self, cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_commands(self.spec.clone(), cwd, self.timeouts)
    }

    fn probe_models(&self, cwd: &Path) -> ProbeReply<ProbedModels> {
        probe_models(self.spec.clone(), cwd, self.timeouts)
    }

    fn release_warm(&self, conversation_id: ConversationId) -> WarmRelease {
        release_parked(&self.parking, conversation_id, self.timeouts)
    }

    fn warm_chats(&self) -> Vec<ConversationId> {
        self.parking.live(|parked| parked.alive())
    }

    fn warm_activity(&self, conversation_id: ConversationId) -> Option<WarmActivity> {
        parked_activity(&self.parking, conversation_id)
    }
}
