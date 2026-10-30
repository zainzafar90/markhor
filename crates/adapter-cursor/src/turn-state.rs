use std::collections::VecDeque;
use std::time::Duration;

use markhor_contract::adapter::AdapterEvent;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

use crate::ending::{TurnEnd, TurnFacts};
use crate::normalize::Normalizer;
use crate::timeouts::Timeouts;

/* a tool may run long; its silence is not the agent's */
const TOOL_SILENCE_FACTOR: u32 = 6;

/* events the consumer has not taken before reading pauses */
const OUTBOX_LIMIT: usize = 256;

/* a pipe a detached tool kept open ends the run after this */
const EXIT_DRAIN: Duration = Duration::from_secs(2);

pub enum Outcome {
    Result(TurnEnd),
    /* a watchdog reason, or None when the agent ended on its own */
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
        }
    }

    pub fn exited(&self) -> bool {
        self.exited_at.is_some()
    }

    pub fn drain_deadline(&self) -> Instant {
        self.exited_at.map_or(self.started, |at| at + EXIT_DRAIN)
    }

    pub fn outbox_full(&self) -> bool {
        self.outbox.len() >= OUTBOX_LIMIT
    }

    /* a person's stop, or a slow consumer, holds the clock */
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

    /* what is left in the outbox; false: nobody is listening */
    pub async fn flush(&mut self) -> bool {
        while let Some(event) = self.outbox.pop_front() {
            if self.events.send(event).await.is_err() {
                return false;
            }
        }

        true
    }
}
