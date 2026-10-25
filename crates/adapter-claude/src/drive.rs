use tokio::io::{BufReader, Lines};
use tokio::process::{Child, ChildStdout};
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer};

use crate::adapter::Timeouts;
use crate::approval::Approvals;
use crate::ending::TurnFacts;
use crate::escalation::Escalation;
use crate::group::ProcessGroup;
use crate::normalize::{Normalizer, Stop};
use crate::stdin::StdinLink;
use crate::wire::{Frame, parse_frame};

mod signals;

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
                    Ok(None) => return Outcome::NoResult(None),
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
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(watchdog), if self.watchdog_armed() => {
                    return Outcome::NoResult(Some(self.watchdog_reason()));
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

        if let Frame::ControlRequest(control) = frame {
            return self.on_control_request(control).await;
        }

        let normalized = self.normalizer.frame(frame, self.facts.interrupted);

        for event in normalized.events {
            if self.events.send(event).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        normalized.stop.map(Outcome::Stopped)
    }

    fn watchdog_armed(&self) -> bool {
        !self.facts.interrupted && !self.approvals.is_pending()
    }

    fn silence_only(&self) -> bool {
        self.warm || self.normalizer.saw_init()
    }

    fn watchdog_deadline(&self) -> Instant {
        if self.silence_only() {
            return self.last_output + self.timeouts.silence;
        }

        self.started + self.timeouts.init
    }

    fn watchdog_reason(&self) -> String {
        if self.silence_only() {
            return format!("no output for {:?}", self.timeouts.silence);
        }

        format!("no init frame within {:?}", self.timeouts.init)
    }
}
