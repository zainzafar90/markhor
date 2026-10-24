use tokio::time::Instant;

use super::Driver;
use crate::escalation::Escalation;
use crate::group::ProcessGroup;
use crate::wire::interrupt_request_line;

impl Driver {
    pub(super) fn on_interrupt_signal(&mut self, sender_alive: bool) {
        if !sender_alive {
            self.interrupt_open = false;

            return;
        }

        if !*self.interrupt.borrow_and_update() {
            return;
        }

        self.facts.interrupted = true;
        self.stdin.send(interrupt_request_line(&self.interrupt_id));
        self.escalation = Some(Escalation::after_interrupt(&self.timeouts));
    }

    pub(super) fn escalate(&mut self, group: &ProcessGroup) {
        self.escalation = self
            .escalation
            .take()
            .and_then(|step| step.fire(group, &self.timeouts));
    }

    pub(super) fn escalation_deadline(&self) -> Instant {
        self.escalation
            .as_ref()
            .map_or(self.started, Escalation::deadline)
    }
}
