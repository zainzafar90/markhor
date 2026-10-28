use serde_json::Value;
use tokio::time::Instant;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::ids::NativeSessionId;

use crate::context_window::stats_fill;
use crate::drive_state::{Driver, Outcome, Phase};
use crate::ending::{TurnEnd, settled_end};
use crate::retry::endless_retry;
use crate::session_state::switched_session;
use crate::wire::{
    CLEAR_ID, COMMANDS_ID, Frame, PROMPT_ID, STATE_ID, STATS_ID, parse_frame, text_at,
};

/* events that prove the run is under way */
const RUN_EVENTS: [&str; 6] = [
    "agent_start",
    "turn_start",
    "message_start",
    "message_update",
    "message_end",
    "tool_execution_start",
];

impl Driver {
    pub fn on_line(&mut self, line: &str) -> Option<Outcome> {
        let frame = parse_frame(line);

        if let Ok(Frame::Event { kind, body }) = &frame {
            if endless_retry(kind, body) {
                self.retry_storm = true;
            } else if kind == "auto_retry_end" {
                self.retry_storm = false;
            }
        }

        if !self.retry_storm {
            self.last_output = Instant::now();
        }

        if self.phase != Phase::Booting {
            self.facts.saw_turn_output = true;
        }

        match frame {
            Ok(Frame::Response { id, outcome }) => self.on_response(&id, outcome),
            Ok(Frame::Dialog(body)) => {
                self.on_dialog(&body);

                None
            }
            Ok(Frame::Event { kind, body }) => self.on_event(&kind, &body),
            Err(error) => {
                tracing::debug!(%error, "ignored unparsable pi stdout line");

                None
            }
        }
    }

    fn on_response(&mut self, id: &str, outcome: Result<Value, String>) -> Option<Outcome> {
        match id {
            STATE_ID => self.on_state(outcome),
            COMMANDS_ID => self.on_commands(outcome),
            PROMPT_ID if self.request.compacts() => self.on_compacted(outcome),
            PROMPT_ID => self.on_prompt(outcome),
            /* pi refuses some prompts without their id */
            "" if self.phase == Phase::Prompting && outcome.is_err() => {
                self.on_response(PROMPT_ID, outcome)
            }
            "" if self.steers.awaiting_answer() => {
                self.on_steer_answer(outcome);

                None
            }
            CLEAR_ID => self.on_clear_answer(outcome),
            STATS_ID
                if self.phase == Phase::Settling
                    && !self.clear_pending
                    && !self.steers.awaiting_answer() =>
            {
                Some(self.finish(outcome.ok().as_ref()))
            }
            other => {
                tracing::debug!(id = other, ?outcome, "ignored pi response");

                None
            }
        }
    }

    fn on_prompt(&mut self, outcome: Result<Value, String>) -> Option<Outcome> {
        let accepted = match outcome {
            Ok(accepted) => accepted,
            Err(error) => {
                return stopped(TurnEnd::native_failure(format!(
                    "pi refused the prompt: {error}"
                )));
            }
        };

        if accepted.get("disposition").and_then(Value::as_str) == Some("handled") {
            let status = match self.facts.interrupted {
                true => TurnEndStatus::Interrupted,
                false => TurnEndStatus::Completed,
            };

            return stopped(TurnEnd::new(status, None));
        }

        self.phase = Phase::Running;
        self.announce();
        self.send_abort();
        self.write_steer();

        None
    }

    fn on_event(&mut self, kind: &str, body: &Value) -> Option<Outcome> {
        if self.phase == Phase::Booting || self.wake_open {
            return self.on_wake_event(kind);
        }

        if self.phase == Phase::Prompting && RUN_EVENTS.contains(&kind) {
            self.announce();
        }

        if kind == "message_start" && text_at(body, "/message/role") == "user" {
            self.on_user_message();
        }

        let events = self.normalizer.event(kind, body);

        self.emit(events);

        match kind {
            "agent_settled" if matches!(self.phase, Phase::Prompting | Phase::Running) => {
                self.normalizer.stop.aborted |= body["aborted"] == true;
                self.settled = Some(settled_end(&self.normalizer.stop, self.facts.interrupted));
                self.phase = Phase::Settling;
                self.settle_by = Instant::now() + self.timeouts.kill_grace;
                self.settle_steers();
            }
            "extension_error" => tracing::warn!(
                extension = %body["extensionPath"],
                event = %body["event"],
                error = %body["error"],
                "pi extension failed"
            ),
            _ => {}
        }

        None
    }

    pub fn announce(&mut self) {
        if self.announced {
            return;
        }

        self.announced = true;

        let started = AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(self.request.native_session_id.0.clone()),
            model: self.model.clone(),
        };

        self.emit(vec![started]);
    }

    /* None: pi sent no session stats in time */
    pub fn finish(&mut self, stats: Option<&Value>) -> Outcome {
        let ours = &self.request.native_session_id.0;

        self.session_switched = stats.is_some_and(|stats| switched_session(stats, ours));

        if self.session_switched {
            tracing::warn!("a pi extension switched sessions; pi is not kept warm");
        }

        let stats = stats.filter(|_| !self.session_switched);
        let usage = self.normalizer.usage.finish(stats);
        let context = stats.and_then(stats_fill);

        self.emit(usage.map(AdapterEvent::Usage).into_iter().collect());
        self.emit(context.map(AdapterEvent::Context).into_iter().collect());

        let end = self.settled.take().unwrap_or_else(|| {
            TurnEnd::new(
                TurnEndStatus::Unknown,
                Some("pi settled without an end".into()),
            )
        });

        Outcome::Stopped(end)
    }
}

pub fn stopped(end: TurnEnd) -> Option<Outcome> {
    Some(Outcome::Stopped(end))
}
