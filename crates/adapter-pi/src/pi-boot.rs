use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::RunNotice;
use serde_json::Value;

use crate::context_window::compact_line;
use crate::drive_state::{Driver, Outcome, Phase};
use crate::ending::TurnEnd;
use crate::frames::stopped;
use crate::session_state::{Opened, check_session, guard_loaded, native_busy, state_model};
use crate::wire::{COMMANDS_ID, STATE_ID, command_line, prompt_line};

impl Driver {
    pub fn on_state(&mut self, outcome: Result<Value, String>) -> Option<Outcome> {
        let state = match outcome {
            Ok(state) => state,
            Err(error) => return stopped(TurnEnd::failed(format!("pi get_state failed: {error}"))),
        };

        match check_session(&self.request, &state) {
            Ok(Opened::Fresh) => self.emit(vec![AdapterEvent::Notice(RunNotice::context_lost())]),
            Ok(Opened::AsAsked) => {}
            Err(error) => return stopped(TurnEnd::failed(error)),
        }

        self.model = match &self.request.model {
            Some(model) => model.clone(),
            None => state_model(&state),
        };

        self.state_pending = false;
        self.wake_open |= match native_busy(&state) {
            Ok(busy) => busy,
            Err(error) => return stopped(TurnEnd::failed(error)),
        };

        if self.wake_open {
            return None;
        }

        if self.guard.roots().is_empty() {
            return self.send_prompt();
        }

        self.stdin.send(command_line(COMMANDS_ID, "get_commands"));

        None
    }

    /* an unloaded guard would leave references writable */
    pub fn on_commands(&mut self, outcome: Result<Value, String>) -> Option<Outcome> {
        let loaded = match outcome {
            Ok(commands) => guard_loaded(&commands),
            Err(error) => {
                return stopped(TurnEnd::failed(format!("pi get_commands failed: {error}")));
            }
        };

        if !loaded {
            return stopped(TurnEnd::failed(
                "pi did not load Markhor's reference guard, so reference folders would be writable",
            ));
        }

        self.send_prompt()
    }

    fn send_prompt(&mut self) -> Option<Outcome> {
        if self.facts.interrupted {
            return stopped(TurnEnd::new(TurnEndStatus::Interrupted, None));
        }

        /* the run would take our prompt as follow-up */
        if self.wake_open || self.state_pending {
            return None;
        }

        self.phase = Phase::Prompting;

        let line = match self.request.compacts() {
            true => compact_line(),
            false => prompt_line(&self.request.text, std::mem::take(&mut self.images)),
        };

        if let Some(ack) = self.prompt_ack.take() {
            self.stdin.send_tracked(line, ack);
        }

        None
    }

    /* its frames are not this turn's */
    pub fn on_wake_event(&mut self, kind: &str) -> Option<Outcome> {
        if kind == "agent_start" {
            self.wake_open = true;
        }

        if kind != "agent_settled" {
            return None;
        }

        self.wake_open = false;

        if !self.state_pending {
            self.state_pending = true;
            self.stdin.send(command_line(STATE_ID, "get_state"));
        }

        None
    }
}
