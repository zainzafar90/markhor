use std::collections::BTreeMap;

use markhor_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer, SteerInput};
use markhor_contract::session_grant::GrantNotices;
use tokio::process::Child;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, sleep_until};

use crate::adapter::Timeouts;
use crate::approval_pending::Pending;
use crate::codex_live::StdoutLines;
use crate::steer_ledger::Steers;
use crate::ending::{TurnEnd, TurnFacts};
use crate::group::ProcessGroup;
use crate::interrupt::Escalation;
use crate::normalize::Normalizer;
use crate::reference::ReferenceGuard;
use crate::session::Session;
use crate::stdin::StdinLink;

#[path = "drive-watchdog.rs"]
mod watchdog;

pub enum Stop {
    Turn(TurnEnd),
    Reject(TurnEnd),
}

pub enum Outcome {
    Stopped(Stop),
    NoResult(Option<String>),
    AdapterGone,
    ConsumerGone,
}

pub struct Driver {
    pub facts: TurnFacts,
    pub stdin: StdinLink,
    pub session: Session,
    pub normalizer: Normalizer,
    pub events: mpsc::Sender<AdapterEvent>,
    pub turn_queued: bool,
    pub turn_ack: Option<oneshot::Sender<bool>>,
    pub turn_written: oneshot::Receiver<bool>,
    pub written_known: bool,
    pub interrupt_sent: bool,
    pub last_output: Instant,
    pub pending: BTreeMap<String, Pending>,
    pub interrupt: watch::Receiver<bool>,
    pub steers: Steers,
    shutdown: watch::Receiver<()>,
    pub(crate) decisions: mpsc::Receiver<ApprovalDecision>,
    decisions_open: bool,
    pub(crate) answers: mpsc::Receiver<QuestionAnswer>,
    answers_open: bool,
    pub timeouts: Timeouts,
    pub started: Instant,
    pub interrupt_open: bool,
    pub escalation: Option<Escalation>,
    pub guard: ReferenceGuard,
    /* notifications waiting for this turn's id */
    pub held: Vec<(String, serde_json::Value)>,
    /* server requests read while parked */
    pub parked_lines: Vec<String>,
    /* the leader exited before we stopped it */
    pub exited: bool,
    pub grants: GrantNotices,
    pub mcp_listed: bool,
}

impl Driver {
    pub fn new(
        stdin: StdinLink,
        session: Session,
        events: mpsc::Sender<AdapterEvent>,
        channels: (
            watch::Receiver<bool>,
            watch::Receiver<()>,
            mpsc::Receiver<ApprovalDecision>,
            mpsc::Receiver<QuestionAnswer>,
        ),
        steers: mpsc::Receiver<SteerInput>,
        timeouts: Timeouts,
        guard: ReferenceGuard,
    ) -> Self {
        let now = Instant::now();
        let (turn_ack, turn_written) = oneshot::channel();
        let compacting = session.compacts();
        let mcp_listed = session.opened().is_some();

        Self {
            facts: TurnFacts::default(),
            stdin,
            session,
            normalizer: Normalizer::new(compacting),
            events,
            turn_queued: false,
            turn_ack: Some(turn_ack),
            turn_written,
            written_known: false,
            interrupt_sent: false,
            last_output: now,
            pending: BTreeMap::new(),
            interrupt: channels.0,
            steers: Steers::new(steers),
            shutdown: channels.1,
            decisions: channels.2,
            decisions_open: true,
            answers: channels.3,
            answers_open: true,
            timeouts,
            started: now,
            interrupt_open: true,
            escalation: None,
            guard,
            held: Vec::new(),
            parked_lines: Vec::new(),
            exited: false,
            grants: GrantNotices::default(),
            mcp_listed,
        }
    }

    pub async fn drive(
        &mut self,
        lines: &mut StdoutLines,
        child: &mut Child,
        group: &ProcessGroup,
    ) -> Outcome {
        let opening = self.session.opening();

        if let Some(outcome) = self.advance(opening).await {
            return outcome;
        }

        for line in std::mem::take(&mut self.parked_lines) {
            if let Some(outcome) = self.on_line(&line).await {
                return outcome;
            }
        }

        loop {
            let watchdog = self.watchdog_deadline();
            let escalation = self.escalation_deadline();

            tokio::select! {
                line = lines.next_line() => match line {
                    Ok(Some(line)) => {
                        if let Some(outcome) = self.on_line(&line).await {
                            return outcome;
                        }
                    }
                    Ok(None) => return Outcome::NoResult(None),
                    Err(error) => {
                        tracing::warn!(%error, "codex stdout read failed");

                        return Outcome::NoResult(None);
                    }
                },
                written = &mut self.turn_written, if self.turn_queued && !self.written_known => {
                    self.facts.turn_sent = written.unwrap_or(false);
                    self.written_known = true;
                }
                changed = self.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok());
                }
                decision = self.decisions.recv(), if self.decisions_open => match decision {
                    Some(decision) => {
                        if let Some(outcome) = self.on_decision(decision).await {
                            return outcome;
                        }
                    }
                    None => self.decisions_open = false,
                },
                answer = self.answers.recv(), if self.answers_open => match answer {
                    Some(answer) => self.on_answer(answer),
                    None => self.answers_open = false,
                },
                steer = self.steers.inbox.recv(), if self.steers.open => {
                    if let Some(outcome) = self.on_steer(steer).await {
                        return outcome;
                    }
                }
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(watchdog), if self.watchdog_armed() => {
                    return Outcome::NoResult(Some(self.watchdog_reason()));
                }
                status = child.wait(), if !self.exited => {
                    tracing::debug!(?status, "codex leader exited");
                    self.exited = true;
                    group.kill();
                }
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }
}
