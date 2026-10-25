use serde_json::Value;
use zenro_contract::adapter::{AdapterEvent, SteerInput};

use crate::drive_state::{Driver, Phase};
use crate::wire::{CLEAR_ID, command_line, steer_line};

impl Driver {
    pub fn on_steer(&mut self, steer: SteerInput) {
        self.steers.push(steer);
        self.write_steer();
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
    }

    pub fn on_user_message(&mut self) {
        if let Some(command_id) = self.steers.on_user_message() {
            self.emit(vec![AdapterEvent::SteerDelivered { command_id }]);
        }
    }

    /* a later warm turn must not run them */
    pub fn clear_held_steers(&mut self) {
        if self.steers.held_by_pi() {
            self.stdin.send(command_line(CLEAR_ID, "clear_queue"));
        }
    }
}
