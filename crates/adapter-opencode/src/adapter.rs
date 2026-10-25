use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};
use zenro_contract::adapter::{
    Adapter, AdapterError, AdapterNotes, Capabilities, CutError, CutPoint, CutQuery, ProbeError,
    ProbeReply, TurnHandle, TurnRequest, probe_answer,
};
use zenro_contract::agent_commands::{AgentCommand, compact_command};
use zenro_contract::model_list::ProbedModels;
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::history::{Plan, answered, plan, reconcile};
use crate::launch::{BINARY_ENV, configured_binary, resolve_binary, validate_request};
use crate::model_list::{PROBE_LIMIT, list_models};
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
            binary: configured_binary(binary, std::env::var_os(BINARY_ENV)),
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
        }
    }

    /* the cut is exclusive: before the dropped turn's own message */
    fn resolve_cut(&self, query: CutQuery) -> Result<CutPoint, CutError> {
        Ok(Some(prompt_message_id(query.drops_run)))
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

    /* prompts never expand /name; only /compact routes */
    fn probe_commands(&self, _cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_answer(Ok(vec![compact_command()]))
    }

    /* only asks a server that already runs */
    fn probe_models(&self, _cwd: &Path) -> ProbeReply<ProbedModels> {
        let Some(live) = self.server.running() else {
            let idle = "no OpenCode server is running".to_owned();

            return probe_answer(Err(ProbeError::Unavailable(idle)));
        };
        let Ok(runtime) = Handle::try_current() else {
            return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
        };
        let (reply, receiver) = oneshot::channel();
        let limit = self.timeouts.request.min(PROBE_LIMIT);

        runtime.spawn(async move {
            let answer = list_models(&live.endpoint, limit).await;

            if reply.send(answer).is_err() {
                tracing::debug!("opencode model list answered after its caller left");
            }
        });

        receiver
    }
}
