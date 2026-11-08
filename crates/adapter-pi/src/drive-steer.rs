use markhor_contract::adapter::{AdapterEvent, SteerInput};
use markhor_contract::agent_input_limits::{InputOverload, MAX_QUEUED_LINES};
use serde_json::Value;

use crate::drive_state::{Driver, Phase};
use crate::steer_queue::line_bytes;
use crate::wire::steer_line;

impl Driver {
    pub fn on_steer(&mut self, steer: SteerInput) {
        /* the server sent these declines before the steer */
        while let Ok(decision) = self.channels.decisions.try_recv() {
            self.on_decision(decision);
        }

        while let Ok(answer) = self.channels.answers.try_recv() {
            self.on_answer(answer);
        }

        if let Some(overload) = self.steer_refusal(&steer) {
            tracing::warn!(command_id = %steer.command_id, %overload, "steer refused; it stays undelivered");

            return;
        }

        self.steers.push(steer);
        self.write_steer();
    }

    fn steer_refusal(&self, steer: &SteerInput) -> Option<InputOverload> {
        if self.steers.is_full() {
            return Some(InputOverload::Lines {
                limit: MAX_QUEUED_LINES,
            });
        }

        let line = line_bytes(steer);

        self.stdin
            .room_for(self.steers.waiting_bytes().saturating_add(line))
            .err()
    }

    /* only a running, unsettled prompt takes steers */
    pub fn write_steer(&mut self) {
        let open = self.phase == Phase::Running && !self.facts.interrupted && !self.exited;

        if !open {
            return;
        }

        if let Some(steer) = self.steers.next() {
            self.stdin.send(steer_line(&steer.text));
        }
    }

    pub fn on_steer_answer(&mut self, outcome: Result<Value, String>) {
        let refused = self.steers.on_answer(outcome.is_ok());

        if let (Some(command_id), Err(error)) = (refused, &outcome) {
            tracing::warn!(%command_id, %error, "pi refused a steer; it stays undelivered");
        }

        self.write_steer();

        if self.phase == Phase::Settling {
            self.settle_steers();
        }
    }

    pub fn on_user_message(&mut self) {
        if let Some(command_id) = self.steers.on_user_message() {
            self.emit(vec![AdapterEvent::SteerDelivered { command_id }]);
        }
    }
}
