use std::future::pending;
use std::time::Duration;

use markhor_contract::adapter::TurnRequest;
use serde_json::Value;
use tokio::task::JoinError;
use tokio::time::{sleep, timeout};

use crate::command_api::SlashCommand;
use crate::command_turn_ref::now_millis;
use crate::drive::{Driver, Outcome, PromptTask};
use crate::http::{HttpError, Reply};
use crate::normalize::Step;
use crate::prompt_id::prompt_message_id;
use crate::sse::EventStream;

const RECONNECT_ATTEMPTS: u32 = 5;
const RECONNECT_DELAY: Duration = Duration::from_millis(200);
const RECONNECT_OPEN: Duration = Duration::from_secs(2);
const PROMPT_SETTLE: Duration = Duration::from_secs(2);

impl Driver {
    pub async fn on_prompt(
        &mut self,
        joined: Result<Result<Reply, HttpError>, JoinError>,
    ) -> Option<Outcome> {
        match joined {
            Ok(Ok(reply)) if reply.is_success() => {
                self.facts.prompt_accepted = true;
                self.anchor = reply.json().ok().and_then(|value| {
                    value
                        .pointer("/data/id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                });
            }
            Ok(Ok(reply)) if self.session_vanished(&reply) => return self.start_fresh().await,
            Ok(Ok(reply)) => {
                if reply.status < 500 || !self.prompt_stored().await {
                    return Some(Outcome::Rejected(format!(
                        "OpenCode rejected the prompt: {}",
                        reply.excerpt()
                    )));
                }

                tracing::warn!(
                    status = reply.status,
                    "opencode may have stored the prompt it errored on"
                );
                self.facts.prompt_accepted = true;
                self.anchor = self.prompt_id.clone();
            }
            Ok(Err(HttpError::Unreachable(reason))) => {
                return Some(Outcome::Rejected(format!(
                    "prompt never reached OpenCode: {reason}"
                )));
            }
            Ok(Err(HttpError::Unanswered(reason))) => {
                tracing::warn!(%reason, "opencode prompt outcome unknown");
                self.facts.prompt_accepted = true;
            }
            Err(error) => {
                tracing::warn!(%error, "opencode prompt task failed");
                self.facts.prompt_accepted = true;
            }
        }

        if self.facts.interrupted {
            self.send_interrupt();
        }

        self.release_steers().await;

        if !self.reconcile_pending {
            return None;
        }

        self.reconcile_pending = false;

        match self.reconcile().await {
            Ok(step) => self.apply(step).await,
            Err(reason) => Some(Outcome::NoResult(Some(reason))),
        }
    }

    /* a command's message id is OpenCode's, not ours */
    pub fn expect(&mut self, request: &TurnRequest, command: Option<&SlashCommand>) {
        self.prompt_id =
            (!request.compacts() && command.is_none()).then(|| prompt_message_id(request.run_id));
        self.command = command.is_some();
        self.command_ref_due = self.command;
        self.command_since = now_millis();
        /* a lost reply must not lose the anchor */
        self.anchor = self.prompt_id.clone();
    }

    /* 5xx may follow a stored prompt or command */
    async fn prompt_stored(&self) -> bool {
        let Some(id) = &self.prompt_id else {
            return self.command;
        };

        match self.api.holds_message(id).await {
            Ok(stored) => stored,
            Err(error) => {
                tracing::warn!(%error, "could not look for the opencode prompt");

                true
            }
        }
    }

    /* a server that died may still have answered */
    pub async fn resolve_prompt(&mut self) {
        let Some(mut task) = self.prompt.take() else {
            return;
        };

        match timeout(PROMPT_SETTLE, &mut task).await {
            Ok(Ok(Ok(reply))) => {
                let stored = reply.status >= 500 && self.prompt_stored().await;

                self.facts.prompt_accepted = reply.is_success() || stored;
            }
            Ok(Ok(Err(HttpError::Unreachable(_)))) => self.facts.prompt_accepted = false,
            Err(_) => {
                task.abort();
                let _ = task.await;

                self.facts.prompt_accepted = true;
            }
            _ => self.facts.prompt_accepted = true,
        }
    }

    /* the bus never replays missed events */
    pub async fn recover(&mut self) -> Result<(EventStream, Step), Option<String>> {
        self.normalizer.degraded = true;

        for attempt in 1..=RECONNECT_ATTEMPTS {
            if self.live.is_gone() {
                return Err(None);
            }

            sleep(RECONNECT_DELAY).await;

            match EventStream::open(&self.live.endpoint, RECONNECT_OPEN).await {
                Ok(stream) => {
                    let step = self.reconcile().await.map_err(Some)?;

                    tracing::info!(attempt, "opencode event stream reconnected");

                    return Ok((stream, step));
                }
                Err(error) => tracing::debug!(attempt, %error, "opencode stream reconnect failed"),
            }
        }

        if self.live.is_gone() {
            return Err(None);
        }

        Err(Some(
            "OpenCode event stream lost and did not reconnect".to_owned(),
        ))
    }

    pub async fn reconcile(&mut self) -> Result<Step, String> {
        /* prompt may be unseen while reply streams */
        self.reconcile_pending = self.prompt.is_some();

        if self.anchor.is_none() && !self.command_ref_due {
            return Ok(Step::default());
        }

        let messages = self.api.messages().await?;
        let turn_ref = self.adopt_command_turn(&messages);
        let Some(anchor) = self.anchor.clone() else {
            return Ok(Step::default());
        };
        let mut step = self
            .normalizer
            .reconcile(&messages, &anchor, &mut self.steering);

        if let Some(event) = turn_ref {
            step.relevant = true;
            step.events.insert(0, event);
        }

        Ok(step)
    }
}

pub async fn poll_prompt(
    prompt: &mut Option<PromptTask>,
) -> Result<Result<Reply, HttpError>, JoinError> {
    match prompt {
        Some(task) => task.await,
        None => pending().await,
    }
}
