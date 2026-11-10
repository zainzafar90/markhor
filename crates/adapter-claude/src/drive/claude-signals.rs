use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision, QuestionAnswer};
use markhor_contract::turn_input::SteerInput;
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::{Driver, Outcome};
use crate::approval::Reaction;
use crate::control::ControlRequest;
use crate::escalation::Escalation;
use crate::group::ProcessGroup;
use crate::wire_control::interrupt_request_line;

#[path = "drive-steer.rs"]
mod steer;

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
        self.steering.clear();

        for line in self.approvals.deny_all() {
            self.stdin.send(line);
        }

        self.stdin.send(interrupt_request_line(&self.interrupt_id));
        self.escalation = Some(Escalation::after_interrupt(&self.timeouts));
    }

    pub(super) async fn on_control_request(&mut self, control: ControlRequest) -> Option<Outcome> {
        let origin = self.normalizer.approval_origin(&control.request);

        match self.approvals.on_request(control) {
            Reaction::Reply(line) => {
                self.stdin.send(line);

                None
            }
            Reaction::Ask(event) => self
                .events
                .send(with_origin(event, origin))
                .await
                .err()
                .map(|_| Outcome::ConsumerGone),
        }
    }

    pub(super) fn on_decision(&mut self, decision: Option<ApprovalDecision>) {
        let Some(decision) = decision else {
            self.decisions_open = false;

            return;
        };

        let remembers = decision.answer == ApprovalAnswer::AllowSession
            && self.approvals.can_remember(&decision.native_id);
        let native_id = decision.native_id.clone();

        if let Some(line) = self.approvals.decide(decision) {
            if remembers {
                let (done, written) = oneshot::channel();

                self.stdin.send_tracked(line, done);
                self.grants
                    .announce(written, self.events.clone(), native_id);
            } else {
                self.stdin.send(line);
            }

            self.last_output = Instant::now();
        }
    }

    pub(super) fn on_answer(&mut self, answer: Option<QuestionAnswer>) {
        let Some(answer) = answer else {
            self.answers_open = false;

            return;
        };

        if let Some(line) = self.approvals.answer(answer) {
            self.stdin.send(line);
            self.last_output = Instant::now();
        }
    }

    pub(super) async fn on_steer(&mut self, steer: Option<SteerInput>) -> Option<Outcome> {
        let Some(steer) = steer else {
            self.steering.inbox.close();

            return None;
        };

        if self.facts.interrupted {
            tracing::debug!(command_id = %steer.command_id, "steer after stop not written");

            return None;
        }

        self.reply_before_steer();

        if let Err(overload) = self.stdin.room_for(steer.text.len()) {
            tracing::warn!(command_id = %steer.command_id, %overload, "steer refused; the server queues it");

            let refused = AdapterEvent::SteerRefused {
                command_id: steer.command_id,
                reason: overload.to_string(),
            };

            return self
                .events
                .send(refused)
                .await
                .err()
                .map(|_| Outcome::ConsumerGone);
        }

        let tools_idle = self.background_agents_for_steer();
        let line = self.steering.write(steer, tools_idle);

        self.stdin.send(line);

        None
    }

    /* the server sent these declines before the steer */
    fn reply_before_steer(&mut self) {
        while let Ok(decision) = self.decisions.try_recv() {
            self.on_decision(Some(decision));
        }

        while let Ok(answer) = self.answers.try_recv() {
            self.on_answer(Some(answer));
        }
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

fn with_origin(event: AdapterEvent, label: Option<String>) -> AdapterEvent {
    match event {
        AdapterEvent::ApprovalRequested {
            native_id,
            tool_name,
            summary,
            can_allow_session,
            ..
        } => AdapterEvent::ApprovalRequested {
            native_id,
            tool_name,
            summary,
            can_allow_session,
            origin: label,
        },
        other => other,
    }
}
