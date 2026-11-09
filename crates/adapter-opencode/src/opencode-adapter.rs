use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_contract::adapter::{
    Adapter, AdapterError, AdapterNotes, Capabilities, CutError, CutPoint, CutQuery, ProbeReply,
    TailQuery, TurnHandle, TurnRequest,
};
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::model_list::ProbedModels;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};

use crate::command_api::probe_commands;
use crate::fork_boundary::session_tail;
use crate::history::{Plan, answered, plan, reconcile};
use crate::launch::{BINARY_ENV, configured_binary, resolve_binary, validate_request};
use crate::model_list::PROBE_LIMIT;
use crate::model_list_live::probe_models;
use crate::prompt_files::image_files;
use crate::prompt_id::prompt_message_id;
use crate::reference::reference_rules;
use crate::server::{ServerSlot, Starting};
use crate::subagents::subagent_rules;
use crate::turn::{TurnSetup, run_turn};
use crate::turn_controls::mode_rules;

const EVENT_BUFFER: usize = 256;
const DECISION_BUFFER: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub start: Duration,
    pub request: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
    /* a completed end waits for sent steers */
    pub steer_hold: Duration,
    /* no event, not even a heartbeat */
    pub quiet: Duration,
    pub server_idle: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            start: Duration::from_secs(30),
            request: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
            steer_hold: Duration::from_secs(30),
            quiet: Duration::from_secs(45),
            server_idle: Duration::from_secs(600),
        }
    }
}

pub struct OpenCodeAdapter {
    binary: PathBuf,
    timeouts: Timeouts,
    /* dropped first: turns see shutdown, not death */
    shutdown: watch::Sender<()>,
    /* dropping it kills the server */
    server: ServerSlot,
}

impl OpenCodeAdapter {
    pub fn new(binary: Option<PathBuf>, timeouts: Timeouts) -> Self {
        let (shutdown, _) = watch::channel(());

        Self {
            binary: configured_binary(binary, markhor_contract::env_names::var_os(BINARY_ENV)),
            timeouts,
            shutdown,
            server: ServerSlot::new(timeouts.start, timeouts.server_idle),
        }
    }

    pub fn from_env() -> Self {
        Self::new(None, Timeouts::default())
    }

    fn server_for(&self, cwd: &str) -> Result<(Handle, Starting), AdapterError> {
        let binary = resolve_binary(&self.binary, std::env::var_os("PATH"))?;

        let runtime = Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let server = self
            .server
            .ensure(&binary, cwd)
            .map_err(AdapterError::Spawn)?;

        Ok((runtime, server))
    }
}

impl Adapter for OpenCodeAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: true,
            interrupt: true,
            model_in_place: false,
            fork: true,
            references: true,
        }
    }

    /* the cut is exclusive of the dropped message */
    fn resolve_cut(&self, query: CutQuery) -> Result<CutPoint, CutError> {
        Ok(Some(
            query
                .dropped_ref
                .unwrap_or_else(|| prompt_message_id(query.drops_run)),
        ))
    }

    /* newest message; later ones cut at first send */
    fn resolve_tail(&self, query: TailQuery) -> Result<String, CutError> {
        let (runtime, server) = self
            .server_for(&query.cwd)
            .map_err(|error| CutError::Unreadable(error.to_string()))?;

        runtime.block_on(session_tail(server, &query, self.timeouts.request))
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        validate_request(&request)?;

        let mut rules = mode_rules(&request.controls);

        rules.extend(reference_rules(&request.cwd, &request.references)?);
        rules.extend(subagent_rules(request.subagents));

        let files = image_files(&request.images)?;

        let (runtime, server) = self.server_for(&request.cwd)?;
        let process_group = Some(server.group);

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let (interrupt_tx, interrupt_rx) = watch::channel(false);
        let (decisions_tx, decisions_rx) = mpsc::channel(DECISION_BUFFER);
        let (answers_tx, answers_rx) = mpsc::channel(DECISION_BUFFER);
        let (steers_tx, steers_rx) = mpsc::channel(DECISION_BUFFER);

        let setup = TurnSetup {
            request,
            rules,
            files,
            server,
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
            answers: answers_tx,
            process_group,
        })
    }

    fn reconcile(
        &self,
        request: ReconcileRequest,
    ) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
        let check = match plan(request)? {
            Plan::Check(check) => check,
            Plan::Answer(verdict) => return Ok(answered(verdict)),
        };

        let (runtime, server) = self.server_for(&check.cwd)?;
        let (reply, receiver) = oneshot::channel();

        runtime.spawn(reconcile(check, server, self.timeouts.request, reply));

        Ok(receiver)
    }

    fn attach_notes(&self, notes: AdapterNotes) {
        self.server.attach(notes);
    }

    /* running server else compact only; never starts one */
    fn probe_commands(&self, cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_commands(&self.server, cwd, self.timeouts.request.min(PROBE_LIMIT))
    }

    /* running server else CLI; never starts one */
    fn probe_models(&self, cwd: &Path) -> ProbeReply<ProbedModels> {
        probe_models(&self.server, &self.binary, cwd, self.timeouts.request)
    }
}
