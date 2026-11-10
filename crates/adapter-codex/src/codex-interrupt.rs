use serde_json::Value;
use tokio::time::Instant;

use crate::drive::Driver;
use crate::group::ProcessGroup;
use crate::rpc_error::RpcError;
use crate::wire::INTERRUPT_ID;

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

    /* codex refuses one before turn/started */
    pub fn send_interrupt(&mut self) {
        if !self.facts.interrupted || self.interrupt_sent || !self.turn_started() {
            return;
        }

        if let Some(line) = self.session.interrupt_line() {
            self.stdin.send(line);
            self.interrupt_sent = true;
            self.escalation = Some(Escalation::Terminate(
                Instant::now() + self.timeouts.interrupt_grace,
            ));
        }
    }

    /* true when the reply was the interrupt's */
    pub fn on_interrupt_reply(
        &mut self,
        id: Option<u64>,
        outcome: &Result<Value, RpcError>,
    ) -> bool {
        if id != Some(INTERRUPT_ID) {
            return false;
        }

        if let Err(error) = outcome {
            tracing::warn!(code = ?error.code, "codex refused the interrupt; stopping the process");
            self.escalation = Some(Escalation::Terminate(Instant::now()));
        }

        true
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
