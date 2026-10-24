use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStdout};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, sleep_until};
use zenro_contract::adapter::AdapterEvent;

use crate::adapter::Timeouts;
use crate::ending::{TurnEnd, TurnFacts};
use crate::group::ProcessGroup;
use crate::normalize::Normalizer;
use crate::session::Session;
use crate::stdin::StdinLink;
use crate::wire::initialize_line;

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

enum Escalation {
    Terminate(Instant),
    Kill(Instant),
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
    interrupt: watch::Receiver<bool>,
    shutdown: watch::Receiver<()>,
    timeouts: Timeouts,
    started: Instant,
    interrupt_open: bool,
    escalation: Option<Escalation>,
    exited: bool,
}

impl Driver {
    pub fn new(
        stdin: StdinLink,
        session: Session,
        events: mpsc::Sender<AdapterEvent>,
        channels: (watch::Receiver<bool>, watch::Receiver<()>),
        timeouts: Timeouts,
    ) -> Self {
        let now = Instant::now();
        let (turn_ack, turn_written) = oneshot::channel();

        Self {
            facts: TurnFacts::default(),
            stdin,
            session,
            normalizer: Normalizer::default(),
            events,
            turn_queued: false,
            turn_ack: Some(turn_ack),
            turn_written,
            written_known: false,
            interrupt_sent: false,
            last_output: now,
            interrupt: channels.0,
            shutdown: channels.1,
            timeouts,
            started: now,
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

        self.stdin.send(initialize_line());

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
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(watchdog), if !self.facts.interrupted => {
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

    fn on_interrupt_signal(&mut self, sender_alive: bool) {
        if !sender_alive {
            self.interrupt_open = false;

            return;
        }

        if !*self.interrupt.borrow_and_update() {
            return;
        }

        self.facts.interrupted = true;

        let grace = if self.turn_queued {
            self.timeouts.interrupt_grace
        } else {
            std::time::Duration::ZERO
        };

        self.escalation = Some(Escalation::Terminate(Instant::now() + grace));
        self.send_interrupt();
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
        if self.session.accepted() {
            return self.last_output + self.timeouts.silence;
        }

        self.started + self.timeouts.handshake
    }

    fn watchdog_reason(&self) -> String {
        if self.session.accepted() {
            return format!("no output for {:?}", self.timeouts.silence);
        }

        format!("no handshake within {:?}", self.timeouts.handshake)
    }
}
