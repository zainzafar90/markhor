use tokio::io::{BufReader, Lines};
use tokio::process::{Child, ChildStdout};
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer};

use crate::adapter::Timeouts;
use crate::agent_process::Carry;
use crate::approval::Approvals;
use crate::ending::TurnFacts;
use crate::escalation::Escalation;
use crate::group::ProcessGroup;
use crate::normalize::{Normalizer, Stop};
use crate::parked_agent::track;
use crate::stdin::StdinLink;
use crate::wire::{Frame, parse_frame};

#[path = "drive/drive-fence.rs"]
mod fence;
mod signals;
#[path = "drive/drive-watchdog.rs"]
mod watchdog;

pub use fence::Fence;
use fence::switches_plan;

pub enum Outcome {
    Stopped(Stop),
    NoResult(Option<String>),
    AdapterGone,
    ConsumerGone,
}

pub struct Driver {
    pub facts: TurnFacts,
    pub stdin: StdinLink,
    pub written_known: bool,
    pub normalizer: Normalizer,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
    pub interrupt_id: String,
    pub started: Instant,
    /* warm turns may never send init */
    pub warm: bool,
    pub carry: Carry,
    pub fence: Fence,
    /* set_model and effort requests in flight */
    pub settings_requests: Vec<String>,
    /* the live mode may now differ from launch */
    pub plan_switched: bool,
    pub steering: crate::steer_ledger::SteerLedger,
    last_output: Instant,
    interrupt_open: bool,
    decisions_open: bool,
    answers_open: bool,
    approvals: Approvals,
    escalation: Option<Escalation>,
    exited: bool,
}

impl Driver {
    pub fn new(
        stdin: StdinLink,
        normalizer: Normalizer,
        events: mpsc::Sender<AdapterEvent>,
        channels: (
            watch::Receiver<bool>,
            mpsc::Receiver<ApprovalDecision>,
            mpsc::Receiver<QuestionAnswer>,
            watch::Receiver<()>,
        ),
        timeouts: Timeouts,
        interrupt_id: String,
        approvals: Approvals,
    ) -> Self {
        let now = Instant::now();

        Self {
            facts: TurnFacts::default(),
            stdin,
            written_known: false,
            normalizer,
            events,
            interrupt: channels.0,
            decisions: channels.1,
            answers: channels.2,
            shutdown: channels.3,
            timeouts,
            interrupt_id,
            started: now,
            warm: false,
            carry: Carry::default(),
            fence: Fence::Open,
            settings_requests: Vec::new(),
            plan_switched: false,
            steering: Default::default(),
            last_output: now,
            interrupt_open: true,
            decisions_open: true,
            answers_open: true,
            approvals,
            escalation: None,
            exited: false,
        }
    }

    pub async fn drive(
        &mut self,
        lines: &mut Lines<BufReader<ChildStdout>>,
        child: &mut Child,
        group: &ProcessGroup,
    ) -> Outcome {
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
                    Ok(None) => return self.held_or(Outcome::NoResult(None)).await,
                    Err(error) => {
                        tracing::warn!(%error, "claude stdout read failed");

                        return Outcome::NoResult(None);
                    }
                },
                written = &mut self.stdin.written, if !self.written_known => {
                    self.facts.prompt_written = written.unwrap_or(false);
                    self.written_known = true;
                }
                changed = self.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok());
                }
                decision = self.decisions.recv(), if self.decisions_open => self.on_decision(decision),
                answer = self.answers.recv(), if self.answers_open => self.on_answer(answer),
                steer = self.steering.inbox.next(), if self.steering.inbox.listening() => self.on_steer(steer),
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(watchdog), if self.watchdog_armed() => {
                    return self.held_or(Outcome::NoResult(Some(self.watchdog_reason()))).await;
                }
                status = child.wait(), if !self.exited => {
                    tracing::debug!(?status, "claude leader exited");
                    self.exited = true;
                    group.kill();
                }
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }

    async fn on_line(&mut self, line: &str) -> Option<Outcome> {
        self.facts.saw_stdout = true;
        self.last_output = Instant::now();

        let frame = match parse_frame(line) {
            Ok(frame) => frame,
            Err(error) => {
                tracing::debug!(%error, "ignored unparsable claude stdout line");

                return None;
            }
        };

        track(&mut self.carry, &frame);

        if let Frame::ControlRequest(control) = frame {
            return self.on_control_request(control).await;
        }

        if let Some(outcome) = self.refused_settings(&frame) {
            return Some(outcome);
        }

        if !self.fence.admits(&frame) {
            return None;
        }

        let normalized = self.normalize(frame);

        self.plan_switched |= normalized.events.iter().any(switches_plan);

        for event in normalized.events {
            if self.events.send(event).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        normalized.stop.map(Outcome::Stopped)
    }
}
