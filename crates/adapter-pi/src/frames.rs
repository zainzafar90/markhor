use serde_json::Value;
use tokio::time::Instant;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::ids::NativeSessionId;

use crate::drive::{Driver, Outcome, Phase};
use crate::ending::{TurnEnd, settled_end};
use crate::session_state::{check_session, state_model};
use crate::wire::{Frame, PROMPT_ID, STATE_ID, STATS_ID, command_line, parse_frame, prompt_line};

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
    pub async fn on_line(&mut self, line: &str) -> Option<Outcome> {
        self.last_output = Instant::now();

        if self.phase != Phase::Booting {
            self.facts.saw_turn_output = true;
        }

        match parse_frame(line) {
            Ok(Frame::Response { id, outcome }) => self.on_response(&id, outcome).await,
            Ok(Frame::Dialog(body)) => self.on_dialog(&body).await,
            Ok(Frame::Event { kind, body }) => self.on_event(&kind, &body).await,
            Err(error) => {
                tracing::debug!(%error, "ignored unparsable pi stdout line");

                None
            }
        }
    }

    async fn on_response(&mut self, id: &str, outcome: Result<Value, String>) -> Option<Outcome> {
        match id {
            STATE_ID => self.on_state(outcome),
            PROMPT_ID => self.on_prompt(outcome).await,
            STATS_ID if self.phase == Phase::Settling => {
                Some(self.finish(outcome.ok().as_ref()).await)
            }
            other => {
                tracing::debug!(id = other, ?outcome, "ignored pi response");

                None
            }
        }
    }

    fn on_state(&mut self, outcome: Result<Value, String>) -> Option<Outcome> {
        let state = match outcome {
            Ok(state) => state,
            Err(error) => return stopped(TurnEnd::failed(format!("pi get_state failed: {error}"))),
        };

        if let Err(error) = check_session(&self.request, &state) {
            return stopped(TurnEnd::failed(error));
        }

        if self.facts.interrupted {
            return stopped(TurnEnd::new(TurnEndStatus::Interrupted, None));
        }

        self.model = match &self.request.model {
            Some(model) => model.clone(),
            None => state_model(&state),
        };
        self.phase = Phase::Prompting;

        if let Some(ack) = self.prompt_ack.take() {
            self.stdin
                .send_tracked(prompt_line(&self.request.text), ack);
        }

        None
    }

    async fn on_prompt(&mut self, outcome: Result<Value, String>) -> Option<Outcome> {
        let accepted = match outcome {
            Ok(accepted) => accepted,
            Err(error) => {
                return stopped(TurnEnd::failed(format!("pi refused the prompt: {error}")));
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

        if !self.announce().await {
            return Some(Outcome::ConsumerGone);
        }

        self.send_abort();

        None
    }

    async fn on_event(&mut self, kind: &str, body: &Value) -> Option<Outcome> {
        if self.phase == Phase::Prompting && RUN_EVENTS.contains(&kind) && !self.announce().await {
            return Some(Outcome::ConsumerGone);
        }

        let events = self.normalizer.event(kind, body);

        if !self.emit(events).await {
            return Some(Outcome::ConsumerGone);
        }

        match kind {
            "agent_settled" if matches!(self.phase, Phase::Prompting | Phase::Running) => {
                self.normalizer.stop.aborted |= body["aborted"] == true;
                self.settled = Some(settled_end(&self.normalizer.stop, self.facts.interrupted));
                self.phase = Phase::Settling;
                self.settle_by = Instant::now() + self.timeouts.kill_grace;
                self.stdin.send(command_line(STATS_ID, "get_session_stats"));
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

    async fn announce(&mut self) -> bool {
        if self.announced {
            return true;
        }

        self.announced = true;

        let started = AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(self.request.native_session_id.0.clone()),
            model: self.model.clone(),
        };

        self.emit(vec![started]).await
    }

    /* None: pi sent no session stats in time */
    pub async fn finish(&mut self, stats: Option<&Value>) -> Outcome {
        let usage = self.normalizer.usage.finish(stats);

        if !self
            .emit(usage.map(AdapterEvent::Usage).into_iter().collect())
            .await
        {
            return Outcome::ConsumerGone;
        }

        let end = self.settled.take().unwrap_or_else(|| {
            TurnEnd::new(
                TurnEndStatus::Unknown,
                Some("pi settled without an end".into()),
            )
        });

        Outcome::Stopped(end)
    }
}

fn stopped(end: TurnEnd) -> Option<Outcome> {
    Some(Outcome::Stopped(end))
}
