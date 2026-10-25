use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

use tokio::sync::{mpsc, oneshot, watch};
use zenro_contract::adapter::{
    Adapter, AdapterError, ApprovalDecision, Capabilities, ProbeReply, QuestionAnswer, TurnHandle,
    TurnRequest,
};
use zenro_contract::model_list::ProbedModels;
use zenro_contract::reconcile::{ReconcileRequest, Reconciled, unsupported};
use zenro_contract::usage_limits::{LimitsSource, ObservedLimits};

use crate::fake_barriers::Barriers;
use crate::fake_child::{CHILD_DIRECTIVE, ChildGroup};
use crate::fake_lock::lock;
use crate::fake_probe::FakeProbes;
use crate::fake_reconcile::{
    RECONCILE_ENV, ReconcilePlan, answered, plan_from_body, plan_from_prompt,
};
use crate::fake_script::Script;
use crate::fake_turn::Turn;

enum Plan {
    Run(Script),
    FailStart(String),
}

pub struct FakeAdapter {
    plans: Mutex<VecDeque<Plan>>,
    starts: Mutex<Vec<TurnRequest>>,
    decisions: Arc<Mutex<Vec<ApprovalDecision>>>,
    answers: Arc<Mutex<Vec<QuestionAnswer>>>,
    reconciles: Mutex<Vec<ReconcileRequest>>,
    hanging: Mutex<Vec<oneshot::Sender<Reconciled>>>,
    reconcile_override: Option<ReconcilePlan>,
    barriers: Arc<Barriers>,
    pub probes: FakeProbes,
}

impl FakeAdapter {
    pub fn new(barriers: Arc<Barriers>) -> Arc<Self> {
        Arc::new(Self::with_override(barriers, None))
    }

    /* the env answer beats each prompt's directive */
    pub fn from_env(barriers: Arc<Barriers>) -> Result<Arc<Self>, String> {
        let plan = match std::env::var(RECONCILE_ENV) {
            Ok(body) => Some(
                plan_from_body(&body)
                    .ok_or_else(|| format!("{RECONCILE_ENV}={body} is not a reconcile answer"))?,
            ),
            Err(std::env::VarError::NotPresent) => None,
            Err(error) => return Err(format!("{RECONCILE_ENV}: {error}")),
        };

        Ok(Arc::new(Self::with_override(barriers, plan)))
    }

    fn with_override(barriers: Arc<Barriers>, reconcile_override: Option<ReconcilePlan>) -> Self {
        Self {
            plans: Mutex::new(VecDeque::new()),
            starts: Mutex::new(Vec::new()),
            decisions: Arc::new(Mutex::new(Vec::new())),
            answers: Arc::new(Mutex::new(Vec::new())),
            reconciles: Mutex::new(Vec::new()),
            hanging: Mutex::new(Vec::new()),
            reconcile_override,
            barriers,
            probes: FakeProbes::default(),
        }
    }

    pub fn barriers(&self) -> Arc<Barriers> {
        self.barriers.clone()
    }

    pub fn push_script(&self, script: Script) {
        lock(&self.plans).push_back(Plan::Run(script));
    }

    pub fn fail_next_start(&self, message: &str) {
        lock(&self.plans).push_back(Plan::FailStart(message.to_owned()));
    }

    pub fn starts(&self) -> Vec<TurnRequest> {
        lock(&self.starts).clone()
    }

    pub fn decisions(&self) -> Vec<ApprovalDecision> {
        lock(&self.decisions).clone()
    }

    pub fn answers(&self) -> Vec<QuestionAnswer> {
        lock(&self.answers).clone()
    }

    pub fn reconciles(&self) -> Vec<ReconcileRequest> {
        lock(&self.reconciles).clone()
    }
}

impl Adapter for FakeAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: false,
            interrupt: true,
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let plan = lock(&self.plans).pop_front();
        let script = match plan {
            Some(Plan::FailStart(message)) => return Err(AdapterError::Spawn(message)),
            Some(Plan::Run(script)) => script,
            None => Script::echo(&request),
        };

        let child = request
            .text
            .contains(CHILD_DIRECTIVE)
            .then(ChildGroup::spawn)
            .transpose()?;
        let process_group = child.as_ref().map(ChildGroup::group);

        lock(&self.starts).push(request.clone());

        let (events, receiver) = mpsc::channel(64);
        let (interrupt, interrupt_rx) = watch::channel(false);
        let (decisions, decisions_rx) = mpsc::channel(16);
        let (answers, answers_rx) = mpsc::channel(16);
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
        };

        runtime.spawn(async move {
            turn.play(script).await;

            if let Some(child) = child {
                let _ = tokio::task::spawn_blocking(move || child.stop()).await;
            }
        });

        Ok(TurnHandle {
            events: receiver,
            interrupt,
            decisions,
            process_group,
            answers,
        })
    }

    /* the prompt scripts the answer */
    fn reconcile(
        &self,
        request: ReconcileRequest,
    ) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
        let plan = self
            .reconcile_override
            .clone()
            .or_else(|| plan_from_prompt(&request.prompt));

        lock(&self.reconciles).push(request);

        match plan {
            Some(ReconcilePlan::Answer(answer)) => Ok(answered(answer)),
            Some(ReconcilePlan::Hang) => {
                let (sender, receiver) = oneshot::channel();

                lock(&self.hanging).push(sender);

                Ok(receiver)
            }
            None => Ok(unsupported()),
        }
    }

    fn probe_models(&self, _cwd: &Path) -> ProbeReply<ProbedModels> {
        self.probes.models()
    }

    fn probe_limits(&self, _cwd: &Path) -> ProbeReply<ObservedLimits> {
        self.probes.limits()
    }

    fn limits_source(&self) -> LimitsSource {
        self.probes.limits_source()
    }
}
