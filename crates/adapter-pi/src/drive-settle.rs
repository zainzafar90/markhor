use markhor_contract::adapter::TurnEndStatus;
use serde_json::Value;

use crate::drive_state::{Driver, Outcome};
use crate::ending::TurnEnd;
use crate::wire::{CLEAR_ID, STATS_ID, command_line};

impl Driver {
    /* a later warm turn must not run them */
    pub fn settle_steers(&mut self) {
        if self.steers.awaiting_answer() || self.clear_pending {
            return;
        }

        if self.steers.held_by_pi() {
            self.clear_pending = true;
            self.stdin.send(command_line(CLEAR_ID, "clear_queue"));
        } else {
            self.stdin.send(command_line(STATS_ID, "get_session_stats"));
        }
    }

    pub fn on_clear_answer(&mut self, outcome: Result<Value, String>) -> Option<Outcome> {
        if !self.clear_pending {
            return None;
        }

        if let Err(error) = outcome {
            return Some(uncleared(format!(
                "pi could not clear queued steers: {error}"
            )));
        }

        self.clear_pending = false;
        self.steers.cleared();
        self.stdin.send(command_line(STATS_ID, "get_session_stats"));

        None
    }

    pub fn settlement_expired(&mut self) -> Outcome {
        if self.steers.awaiting_answer() || self.clear_pending {
            return uncleared("pi did not confirm queued steers were cleared".to_owned());
        }

        self.finish(None)
    }
}

fn uncleared(reason: String) -> Outcome {
    Outcome::Stopped(TurnEnd::new(TurnEndStatus::Unknown, Some(reason)))
}
