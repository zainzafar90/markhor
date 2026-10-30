use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;

use markhor_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, SteerInput, TurnRequest,
};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

use crate::adapter::Timeouts;
use crate::dialog::Pending;
use crate::ending::{TurnEnd, TurnFacts};
use crate::interrupt::Escalation;
use crate::normalize::Normalizer;
use crate::reference::ReferenceGuard;
use crate::stdin::StdinLink;
use crate::steer_queue::SteerQueue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Booting,
    Prompting,
    Running,
    Settling,
}

pub enum Outcome {
    Stopped(TurnEnd),
    NoResult(Option<String>),
    AdapterGone,
    ConsumerGone,
}

pub struct Channels {
    pub interrupt: watch::Receiver<bool>,
    pub shutdown: watch::Receiver<()>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub steers: mpsc::Receiver<SteerInput>,
}

pub struct Driver {
    pub facts: TurnFacts,
    pub stdin: StdinLink,
    pub request: TurnRequest,
    /* taken by the first prompt line */
    pub images: Vec<Value>,
    pub steers: SteerQueue,
    pub clear_pending: bool,
    pub normalizer: Normalizer,
    pub events: mpsc::Sender<AdapterEvent>,
    pub outbox: VecDeque<AdapterEvent>,
    pub guard: ReferenceGuard,
    pub home: Option<PathBuf>,
    pub phase: Phase,
    pub model: String,
    pub announced: bool,
    pub abort_sent: bool,
    pub settled: Option<TurnEnd>,
    pub settle_by: Instant,
    pub pending: BTreeMap<String, Pending>,
    pub prompt_ack: Option<oneshot::Sender<bool>>,
    pub prompt_written: oneshot::Receiver<bool>,
    pub written_known: bool,
    pub channels: Channels,
    pub interrupt_open: bool,
    pub decisions_open: bool,
    pub answers_open: bool,
    pub steers_open: bool,
    pub timeouts: Timeouts,
    pub started: Instant,
    pub last_output: Instant,
    /* set past the retry limit; only auto_retry_end clears it */
    pub retry_storm: bool,
    pub escalation: Option<Escalation>,
    pub exited: bool,
    /* pi's own run, begun while parked */
    pub wake_open: bool,
    pub state_pending: bool,
    pub session_switched: bool,
}

impl Driver {
    pub fn new(
        stdin: StdinLink,
        request: TurnRequest,
        images: Vec<Value>,
        events: mpsc::Sender<AdapterEvent>,
        channels: Channels,
        timeouts: Timeouts,
        guard: ReferenceGuard,
    ) -> Self {
        let now = Instant::now();
        let (prompt_ack, prompt_written) = oneshot::channel();

        Self {
            facts: TurnFacts::default(),
            stdin,
            request,
            images,
            steers: SteerQueue::default(),
            clear_pending: false,
            normalizer: Normalizer::default(),
            events,
            outbox: VecDeque::new(),
            guard,
            home: std::env::var_os("HOME").map(PathBuf::from),
            phase: Phase::Booting,
            model: String::new(),
            announced: false,
            abort_sent: false,
            settled: None,
            settle_by: now,
            pending: BTreeMap::new(),
            prompt_ack: Some(prompt_ack),
            prompt_written,
            written_known: false,
            channels,
            interrupt_open: true,
            decisions_open: true,
            answers_open: true,
            steers_open: true,
            timeouts,
            started: now,
            last_output: now,
            retry_storm: false,
            escalation: None,
            exited: false,
            wake_open: false,
            state_pending: true,
            session_switched: false,
        }
    }
}
