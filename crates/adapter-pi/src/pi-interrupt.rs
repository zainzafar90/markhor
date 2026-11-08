use tokio::time::Instant;

use crate::drive_state::{Driver, Phase};
use crate::group::ProcessGroup;
use crate::wire::{ABORT_ID, CLEAR_ID, command_line};

pub enum Escalation {
    Terminate(Instant),
    Kill(Instant),
}

impl Driver {
    pub fn on_interrupt_signal(&mut self, sender_alive: bool) {
        if !sender_alive {
            self.interrupt_open = false;

            return;
        }

        if !*self.channels.interrupt.borrow_and_update() {
            return;
        }

        self.facts.interrupted = true;

        let grace = match self.phase {
            Phase::Booting => std::time::Duration::ZERO,
            _ => self.timeouts.interrupt_grace,
        };

        self.escalation = Some(Escalation::Terminate(Instant::now() + grace));
        self.cancel_pending();
        self.send_abort();
    }

    /* native abort; queued input cleared first */
    pub fn send_abort(&mut self) {
        if !self.facts.interrupted || self.abort_sent || self.phase != Phase::Running {
            return;
        }

        self.abort_sent = true;
        self.stdin.send(command_line(CLEAR_ID, "clear_queue"));
        self.stdin.send(command_line(ABORT_ID, "abort"));
    }

    pub fn escalate(&mut self, group: &ProcessGroup) {
        match self.escalation.take() {
            Some(Escalation::Terminate(_)) => {
                group.terminate();
                self.escalation = Some(Escalation::Kill(Instant::now() + self.timeouts.kill_grace));
            }
            Some(Escalation::Kill(_)) => group.kill(),
            None => {}
        }
    }

    pub fn escalation_deadline(&self) -> Instant {
        match self.escalation {
            Some(Escalation::Terminate(at) | Escalation::Kill(at)) => at,
            None => self.started,
        }
    }
}
