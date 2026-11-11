use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_contract::adapter::{
    Adapter, AdapterError, Capabilities, ProbeReply, TurnHandle, TurnRequest,
};
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::ids::ConversationId;
use markhor_contract::model_list::ProbedModels;
use markhor_contract::reconcile::{BoundaryAsk, ReconcileRequest, Reconciled};
use markhor_contract::warm::{Parking, WarmActivity, WarmRelease};
use tokio::sync::{mpsc, oneshot, watch};

use crate::boundary::session_boundary;
use crate::command_list::probe_commands;
use crate::drive_state::Channels;
use crate::extension::GuardExtension;
use crate::launch::{
    BINARY_ENV, configured_binary, resolve_binary, spawn_pi, turn_args, valid_session_id,
    validate_request,
};
use crate::model_list::probe_models;
use crate::owner::ProcessOwner;
use crate::parked_pi::ParkedPi;
use crate::pi_version::refuse_old_pi;
use crate::prompt_images::prompt_images;
use crate::reconcile::reconcile_session;
use crate::reference::ReferenceGuard;
use crate::session_file::PiDirs;
pub use crate::timeouts::Timeouts;
use crate::turn::{TurnSetup, run_turn};
use crate::warm_pi::{Agent, release_parked};

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;
const STEER_BUFFER: usize = 16;

pub struct PiAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    dirs: PiDirs,
    /* dropping this stops every live turn */
    shutdown: watch::Sender<()>,
    /* dropping a parked pi ends it */
    parking: Arc<Parking<ParkedPi>>,
    start_owner: Option<ProcessOwner>,
}

impl PiAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts, dirs: PiDirs) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, markhor_contract::env_names::var_os(BINARY_ENV)),
            timeouts,
            dirs,
            shutdown,
            parking: Arc::default(),
            start_owner: None,
        }
    }

    /* cold prompt waits for group record */
    pub fn with_start_owner(mut self, owner: ProcessOwner) -> Self {
        self.start_owner = Some(owner);

        self
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default(), PiDirs::from_env())
    }

    fn spawn_cold(
        &self,
        request: &TurnRequest,
        guard: &ReferenceGuard,
    ) -> Result<Agent, AdapterError> {
        let binary = resolve_binary(&self.binary, std::env::var_os("PATH"))?;

        refuse_old_pi(&binary)?;

        let extension = match guard.roots().is_empty() {
            true => None,
            false => Some(GuardExtension::write()?),
        };
        let args = turn_args(request, extension.as_ref().map(|e| e.path()).as_deref());
        let group = spawn_pi(
            &binary,
            &request.cwd,
            &args,
            request.spawn.origin.as_deref(),
            request.spawn.config_dir.as_deref(),
        )?;

        Ok(Agent::Cold { group, extension })
    }
}

impl Adapter for PiAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: true,
            interrupt: true,
            model_in_place: false,
            /* ponytail: pi forks by entry id once captured */
            fork: false,
            references: true,
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let guard = ReferenceGuard::new(&request.cwd, &request.references)?;
        let images = prompt_images(&request.images)?;

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        /* a dead parked pi drops here, killed */
        let agent = match self.parking.take(request.conversation_id) {
            Some(parked) if parked.alive() => Agent::Warm(parked),
            _ => self.spawn_cold(&request, &guard)?,
        };
        let leader = agent.leader();

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);
        let (answers_tx, answers_rx) = mpsc::channel(DECISION_BUFFER);
        let (steers_tx, steers_rx) = mpsc::channel(STEER_BUFFER);

        let setup = TurnSetup {
            request,
            images,
            guard,
            agent,
            parking: Arc::clone(&self.parking),
            events: events_tx,
            channels: Channels {
                interrupt: interrupt_rx,
                shutdown: self.shutdown.subscribe(),
                decisions: decisions_rx,
                answers: answers_rx,
                steers: steers_rx,
            },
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
            answers: answers_tx,
            process_group: Some(leader),
        })
    }

    /* the CLI's own list; signed-in providers only */
    fn probe_models(&self, cwd: &Path) -> ProbeReply<ProbedModels> {
        probe_models(&self.binary, cwd)
    }

    /* get_commands from a promptless rpc pi */
    fn probe_commands(&self, cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_commands(&self.binary, cwd, self.timeouts)
    }

    fn release_warm(&self, conversation_id: ConversationId) -> WarmRelease {
        release_parked(&self.parking, conversation_id)
    }

    fn warm_chats(&self) -> Vec<ConversationId> {
        self.parking.live(|parked| parked.alive())
    }

    fn warm_activity(&self, conversation_id: ConversationId) -> Option<WarmActivity> {
        self.parking.inspect(conversation_id, ParkedPi::activity)
    }

    fn transcript_boundary(&self, ask: &BoundaryAsk) -> Option<u64> {
        session_boundary(&self.dirs, ask)
    }

    fn reconcile(
        &self,
        request: ReconcileRequest,
    ) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
        if !valid_session_id(&request.native_session_id.0) {
            return Err(AdapterError::InvalidRequest(
                "native session id is not a valid pi session id".to_owned(),
            ));
        }

        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let dirs = self.dirs.clone();
        let (sender, receiver) = oneshot::channel();

        runtime.spawn_blocking(move || {
            let verdict = reconcile_session(&dirs, &request);

            if sender.send(verdict).is_err() {
                tracing::debug!("reconcile answered after its receiver closed");
            }
        });

        Ok(receiver)
    }
}
