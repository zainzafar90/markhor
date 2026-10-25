use std::collections::BTreeMap;
use std::path::PathBuf;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdout};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, sleep_until};
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer, TurnRequest};

use crate::adapter::Timeouts;
use crate::dialog::Pending;
use crate::ending::{TurnEnd, TurnFacts};
use crate::group::ProcessGroup;
use crate::interrupt::Escalation;
use crate::normalize::Normalizer;
use crate::reference::ReferenceGuard;
use crate::stdin::StdinLink;
use crate::wire::{STATE_ID, command_line};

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
}

pub struct Driver {
    pub facts: TurnFacts,
    pub stdin: StdinLink,
    pub request: TurnRequest,
    pub normalizer: Normalizer,
    pub events: mpsc::Sender<AdapterEvent>,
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
    decisions_open: bool,
    answers_open: bool,
    pub timeouts: Timeouts,
    pub started: Instant,
    pub last_output: Instant,
    pub escalation: Option<Escalation>,
    exited: bool,
}

impl Driver {
    pub fn new(
        stdin: StdinLink,
        request: TurnRequest,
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
            normalizer: Normalizer::default(),
            events,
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
            timeouts,
            started: now,
            last_output: now,
            escalation: None,
            exited: false,
        }
    }

    pub async fn drive(
        &mut self,
        stdout: ChildStdout,
        child: &mut Child,
        group: &ProcessGroup,
    ) -> Outcome {
        let mut lines = BufReader::new(stdout).lines();

        self.stdin.send(command_line(STATE_ID, "get_state"));

        loop {
            let watchdog = self.watchdog_deadline();
            let escalation = self.escalation_deadline();
            let watching = !self.facts.interrupted && self.pending.is_empty();

            tokio::select! {
                line = lines.next_line() => match line {
                    Ok(Some(line)) => {
                        if let Some(outcome) = self.on_line(&line).await {
                            return outcome;
                        }
                    }
                    Ok(None) => return Outcome::NoResult(None),
                    Err(error) => {
                        tracing::warn!(%error, "pi stdout read failed");

                        return Outcome::NoResult(None);
                    }
                },
                written = &mut self.prompt_written, if self.prompt_ack.is_none() && !self.written_known => {
                    self.facts.prompt_sent = written.unwrap_or(false);
                    self.written_known = true;
                }
                changed = self.channels.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok());
                }
                decision = self.channels.decisions.recv(), if self.decisions_open => match decision {
                    Some(decision) => self.on_decision(decision),
                    None => self.decisions_open = false,
                },
                answer = self.channels.answers.recv(), if self.answers_open => match answer {
                    Some(answer) => self.on_answer(answer),
                    None => self.answers_open = false,
                },
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(self.settle_by), if self.phase == Phase::Settling => {
                    return self.finish(None).await;
                }
                _ = sleep_until(watchdog), if watching && self.phase != Phase::Settling => {
                    return Outcome::NoResult(Some(self.watchdog_reason()));
                }
                status = child.wait(), if !self.exited => {
                    tracing::debug!(?status, "pi leader exited");
                    self.exited = true;
                    group.kill();
                }
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.channels.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }

    pub async fn emit(&self, events: Vec<AdapterEvent>) -> bool {
        for event in events {
            if self.events.send(event).await.is_err() {
                return false;
            }
        }

        true
    }

    fn watchdog_deadline(&self) -> Instant {
        match self.phase {
            Phase::Booting => self.started + self.timeouts.handshake,
            _ => self.last_output + self.timeouts.silence,
        }
    }

    fn watchdog_reason(&self) -> String {
        match self.phase {
            Phase::Booting => format!("no handshake within {:?}", self.timeouts.handshake),
            _ => format!("no output for {:?}", self.timeouts.silence),
        }
    }
}
