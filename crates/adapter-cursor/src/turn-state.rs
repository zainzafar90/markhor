use std::collections::VecDeque;
use std::time::Duration;

use markhor_contract::adapter::AdapterEvent;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

use crate::ending::{TurnEnd, TurnFacts};
use crate::normalize::Normalizer;
use crate::timeouts::Timeouts;

/* tool silence is not the agent's silence */
const TOOL_SILENCE_FACTOR: u32 = 6;

/* reading pauses when this many events wait */
const OUTBOX_LIMIT: usize = 256;

/* a held pipe ends the run after this */
const EXIT_DRAIN: Duration = Duration::from_secs(2);

pub enum Outcome {
    Result(TurnEnd),
    /* None: the agent ended on its own */
    NoResult(Option<String>),
    AdapterGone,
    ConsumerGone,
}

pub enum Escalation {
    Terminate(Instant),
    Kill(Instant),
}

pub struct Channels {
    pub interrupt: watch::Receiver<bool>,
    pub shutdown: watch::Receiver<()>,
}

pub struct Driver {
    pub facts: TurnFacts,
    pub normalizer: Normalizer,
    pub events: mpsc::Sender<AdapterEvent>,
    pub outbox: VecDeque<AdapterEvent>,
    pub channels: Channels,
    pub interrupt_open: bool,
    pub timeouts: Timeouts,
    pub started: Instant,
    pub last_output: Instant,
    pub saw_frame: bool,
    pub escalation: Option<Escalation>,
    pub exited_at: Option<Instant>,
    pub drain_paused_at: Option<Instant>,
}

impl Driver {
    pub fn new(events: mpsc::Sender<AdapterEvent>, channels: Channels, timeouts: Timeouts) -> Self {
        let now = Instant::now();

        Self {
            facts: TurnFacts::default(),
            normalizer: Normalizer::default(),
            events,
            outbox: VecDeque::new(),
            channels,
            interrupt_open: true,
            timeouts,
            started: now,
            last_output: now,
            saw_frame: false,
            escalation: None,
            exited_at: None,
            drain_paused_at: None,
        }
    }

    pub fn exited(&self) -> bool {
        self.exited_at.is_some()
    }

    pub fn drain_deadline(&self) -> Instant {
        self.exited_at.map_or(self.started, |at| at + EXIT_DRAIN)
    }

    /* a backed-up consumer pauses the drain clock */
    pub fn drain_armed(&self) -> bool {
        self.exited() && !self.outbox_full()
    }

    /* paused time never counts against the drain */
    pub fn sync_drain_pause(&mut self) {
        let full = self.outbox_full();

        match (self.drain_paused_at, self.exited(), full) {
            (None, true, true) => self.drain_paused_at = Some(Instant::now()),
            (Some(since), _, false) => {
                self.exited_at = self.exited_at.map(|at| at + since.elapsed());
                self.drain_paused_at = None;
            }
            _ => {}
        }
    }

    pub fn outbox_full(&self) -> bool {
        self.outbox.len() >= OUTBOX_LIMIT
    }

    /* a stop or slow consumer holds the clock */
    pub fn watchdog_armed(&self) -> bool {
        !self.facts.interrupted && !self.outbox_full()
    }

    pub fn watchdog_deadline(&self) -> Instant {
        if !self.saw_frame {
            return self.started + self.timeouts.handshake;
        }

        let tools = !self.normalizer.open_tools.is_empty();
        let factor = if tools { TOOL_SILENCE_FACTOR } else { 1 };

        self.last_output + self.timeouts.silence * factor
    }

    pub fn watchdog_reason(&self) -> String {
        match self.saw_frame {
            false => format!("no handshake within {:?}", self.timeouts.handshake),
            true => format!("no output for {:?}", self.timeouts.silence),
        }
    }

    pub fn escalation_deadline(&self) -> Instant {
        match self.escalation {
            Some(Escalation::Terminate(at) | Escalation::Kill(at)) => at,
            None => self.started,
        }
    }

    /* false: nobody is listening */
    pub async fn flush(&mut self) -> bool {
        while let Some(event) = self.outbox.pop_front() {
            if self.events.send(event).await.is_err() {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exited_driver() -> Driver {
        let (events, _rx) = mpsc::channel(1);
        let (_i, interrupt) = watch::channel(false);
        let (_s, shutdown) = watch::channel(());
        let mut driver = Driver::new(
            events,
            Channels {
                interrupt,
                shutdown,
            },
            Timeouts::default(),
        );

        driver.exited_at = Some(Instant::now());
        driver
    }

    #[tokio::test]
    async fn the_drain_deadline_waits_while_the_consumer_is_backed_up() {
        let mut driver = exited_driver();

        driver
            .outbox
            .extend((0..OUTBOX_LIMIT).map(|_| AdapterEvent::TextDelta("x".into())));
        driver.sync_drain_pause();
        assert!(!driver.drain_armed());

        tokio::time::sleep(Duration::from_millis(60)).await;
        driver.outbox.pop_front();
        driver.sync_drain_pause();

        assert!(driver.drain_armed());
        assert!(driver.drain_deadline() >= Instant::now() + EXIT_DRAIN - Duration::from_millis(10));
    }
}
