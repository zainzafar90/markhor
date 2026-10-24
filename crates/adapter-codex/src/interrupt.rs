use tokio::time::Instant;

use crate::drive::Driver;
use crate::group::ProcessGroup;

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
        self.decline_pending();
        self.send_interrupt();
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
