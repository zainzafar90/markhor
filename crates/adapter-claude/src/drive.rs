use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStdout};
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};
use zenro_contract::adapter::AdapterEvent;

use crate::adapter::Timeouts;
use crate::ending::TurnFacts;
use crate::group::ProcessGroup;
use crate::normalize::{Normalizer, Stop};
use crate::stdin::StdinLink;
use crate::wire::{interrupt_request_line, parse_frame};

pub enum Outcome {
    Stopped(Stop),
    NoResult(Option<String>),
    AdapterGone,
    ConsumerGone,
}

enum Escalation {
    Terminate(Instant),
    Kill(Instant),
}

pub struct Driver {
    pub facts: TurnFacts,
    pub stdin: StdinLink,
    pub written_known: bool,
    pub normalizer: Normalizer,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
    pub interrupt_id: String,
    pub started: Instant,
    last_output: Instant,
    interrupt_open: bool,
    escalation: Option<Escalation>,
    exited: bool,
}

impl Driver {
    pub fn new(
        stdin: StdinLink,
        normalizer: Normalizer,
        events: mpsc::Sender<AdapterEvent>,
        channels: (watch::Receiver<bool>, watch::Receiver<()>),
        timeouts: Timeouts,
        interrupt_id: String,
    ) -> Self {
        let now = Instant::now();

        Self {
            facts: TurnFacts::default(),
            stdin,
            written_known: false,
            normalizer,
            events,
            interrupt: channels.0,
            shutdown: channels.1,
            timeouts,
            interrupt_id,
            started: now,
            last_output: now,
            interrupt_open: true,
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
        let mut lines: Lines<BufReader<ChildStdout>> = BufReader::new(stdout).lines();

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
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(watchdog), if !self.facts.interrupted => {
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

        let normalized = self.normalizer.frame(frame, self.facts.interrupted);

        for event in normalized.events {
            if self.events.send(event).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        normalized.stop.map(Outcome::Stopped)
    }

    fn on_interrupt_signal(&mut self, sender_alive: bool) {
        if !sender_alive {
            self.interrupt_open = false;

            return;
        }

        if !*self.interrupt.borrow_and_update() {
            return;
        }

        self.facts.interrupted = true;
        self.stdin.send(interrupt_request_line(&self.interrupt_id));
        self.escalation = Some(Escalation::Terminate(
            Instant::now() + self.timeouts.interrupt_grace,
        ));
    }

    fn escalate(&mut self, group: &ProcessGroup) {
        match self.escalation.take() {
            Some(Escalation::Terminate(_)) => {
                group.terminate();
                self.escalation = Some(Escalation::Kill(Instant::now() + self.timeouts.kill_grace));
            }
            Some(Escalation::Kill(_)) => group.kill(),
            None => {}
        }
    }

    fn escalation_deadline(&self) -> Instant {
        match self.escalation {
            Some(Escalation::Terminate(at) | Escalation::Kill(at)) => at,
            None => self.started,
        }
    }

    fn watchdog_deadline(&self) -> Instant {
        if self.normalizer.saw_init() {
            return self.last_output + self.timeouts.silence;
        }

        self.started + self.timeouts.init
    }

    fn watchdog_reason(&self) -> String {
        if self.normalizer.saw_init() {
            return format!("no output for {:?}", self.timeouts.silence);
        }

        format!("no init frame within {:?}", self.timeouts.init)
    }
}
