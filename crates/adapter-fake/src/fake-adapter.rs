use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use markhor_contract::adapter::{
    Adapter, AdapterError, AdapterNotes, ApprovalDecision, Capabilities, CutError, CutPoint,
    CutQuery, ProbeReply, QuestionAnswer, TailQuery, TurnHandle, TurnRequest,
};
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::McpLoginAsk;
use markhor_contract::model_list::ProbedModels;
use markhor_contract::reconcile::{BoundaryAsk, ReconcileRequest, Reconciled};
use markhor_contract::session_store::SessionStore;
use markhor_contract::usage_limits::{LimitsSource, ObservedLimits};
use markhor_contract::warm::{Parking, WarmActivity, WarmRelease};
use tokio::sync::{mpsc, oneshot, watch};

use crate::fake_barriers::Barriers;
use crate::fake_cuts::FakeCuts;
use crate::fake_lock::lock;
use crate::fake_mcp::leave_attach;
use crate::fake_notes::FakeNotes;
use crate::fake_plans::Plan;
use crate::fake_probe::FakeProbes;
use crate::fake_reconcile::ReconcilePlan;
use crate::fake_script::Script;
use crate::fake_sessions::FakeSessions;
use crate::fake_steer::FakeSteers;
use crate::fake_turn::Turn;
use crate::fake_warm::{FakeParked, ParkOnEnd, claim_child, parked_activity, release_parked};

/* every fake turn marks its history here */
pub const FAKE_BOUNDARY: u64 = 42;

pub struct FakeAdapter {
    pub(crate) plans: Mutex<VecDeque<Plan>>,
    pub(crate) starts: Mutex<Vec<TurnRequest>>,
    /* per start: did it reuse a parked turn */
    pub(crate) warm_starts: Mutex<Vec<bool>>,
    pub(crate) parking: Arc<Parking<FakeParked>>,
    pub(crate) release_hangs: AtomicBool,
    pub(crate) decisions: Arc<Mutex<Vec<ApprovalDecision>>>,
    pub(crate) answers: Arc<Mutex<Vec<QuestionAnswer>>>,
    pub(crate) reconciles: Mutex<Vec<ReconcileRequest>>,
    pub(crate) hanging: Mutex<Vec<oneshot::Sender<Reconciled>>>,
    pub(crate) reconcile_override: Option<ReconcilePlan>,
    pub(crate) barriers: Arc<Barriers>,
    pub probes: FakeProbes,
    pub(crate) steering: FakeSteers,
    pub sessions: FakeSessions,
    pub notes: FakeNotes,
    pub cuts: FakeCuts,
}

impl Adapter for FakeAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: true,
            interrupt: true,
            model_in_place: false,
            fork: true,
            references: true,
        }
    }

    fn validate_turn(&self, _request: &TurnRequest) -> Result<(), AdapterError> {
        match lock(&self.plans).front() {
            Some(Plan::Refuse(message)) => Err(AdapterError::InvalidRequest(message.clone())),
            _ => Ok(()),
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        leave_attach(&request)?;
        let plan = lock(&self.plans).pop_front();
        let script = match plan {
            Some(Plan::FailStart(message)) => return Err(AdapterError::Spawn(message)),
            Some(Plan::Refuse(message)) => return Err(AdapterError::InvalidRequest(message)),
            Some(Plan::Run(script)) => script,
            None => Script::echo(&request),
        };

        let claimed = claim_child(&self.parking, &request)?;
        let process_group = claimed.child.as_ref().map(|child| child.group());
        let park = request.keep_warm.then(|| ParkOnEnd {
            parking: self.parking.clone(),
            conversation_id: request.conversation_id,
        });

        lock(&self.starts).push(request.clone());
        lock(&self.warm_starts).push(claimed.warm);

        let (events, receiver) = mpsc::channel(64);
        let (interrupt, interrupt_rx) = watch::channel(false);
        let (decisions, decisions_rx) = mpsc::channel(16);
        let (answers, answers_rx) = mpsc::channel(16);
        let steers = self.steering.listen(&events);
        let turn = Turn {
            request,
            events,
            interrupt: interrupt_rx,
            decisions: Some(decisions_rx),
            received: self.decisions.clone(),
            answers: Some(answers_rx),
            received_answers: self.answers.clone(),
            barriers: self.barriers.clone(),
            sent_output: false,
            child: claimed.child,
            park,
            native_turns: self.cuts.tracking(),
        };

        runtime.spawn(async move {
            if let Some(child) = turn.play(script).await {
                let _ = tokio::task::spawn_blocking(move || child.stop()).await;
            }
        });

        Ok(TurnHandle {
            steers,
            stops: None,
            events: receiver,
            interrupt,
            decisions,
            process_group,
            answers,
        })
    }

    fn transcript_boundary(&self, _ask: &BoundaryAsk) -> Option<u64> {
        Some(FAKE_BOUNDARY)
    }

    /* the prompt scripts the answer */
    fn reconcile(
        &self,
        request: ReconcileRequest,
    ) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
        Ok(self.answer_reconcile(request))
    }

    fn resolve_cut(&self, query: CutQuery) -> Result<CutPoint, CutError> {
        self.cuts.answer(query)
    }

    fn resolve_tail(&self, query: TailQuery) -> Result<String, CutError> {
        self.cuts.tail(query)
    }

    fn attach_notes(&self, notes: AdapterNotes) {
        self.notes.attach(notes);
    }

    fn release_warm(&self, conversation_id: ConversationId) -> WarmRelease {
        release_parked(&self.parking, &self.release_hangs, conversation_id)
    }

    fn warm_chats(&self) -> Vec<ConversationId> {
        self.parking.live(FakeParked::alive)
    }

    fn warm_activity(&self, conversation_id: ConversationId) -> Option<WarmActivity> {
        parked_activity(&self.parking, conversation_id)
    }

    fn probe_models(&self, cwd: &Path) -> ProbeReply<ProbedModels> {
        self.probes.models_in(cwd)
    }

    fn probe_commands(&self, _cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        self.probes.commands()
    }

    fn start_mcp_login(&self, ask: McpLoginAsk<'_>) -> ProbeReply<String> {
        self.probes.login(ask)
    }

    fn probe_limits(&self, _cwd: &Path) -> ProbeReply<ObservedLimits> {
        self.probes.limits()
    }

    fn limits_source(&self) -> LimitsSource {
        self.probes.limits_source()
    }

    fn sessions(&self) -> Option<&dyn SessionStore> {
        Some(&self.sessions)
    }
}
